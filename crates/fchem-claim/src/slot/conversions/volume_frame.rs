//! Volume-basis (densities, energy densities, stress) and flux-frame §12.3 conversion laws (BD-350.05; GF-56 volume).

use super::Mat3;
use crate::refusal::{Refusal, RefusalCode, Result};
use crate::slot::semantics::FluxFrame;

/// Declared swelling volume ratio `J = V / V_dry > 0` with its source (§12.3, §16.7).
#[derive(Clone, Debug, PartialEq)]
pub struct VolumeRatioDecl {
    pub j: f64,
    pub source: String,
}

impl VolumeRatioDecl {
    pub fn validate(&self) -> Result<()> {
        if !self.j.is_finite() || self.j <= 0.0 {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!("volume ratio J={} must be finite and strictly positive", self.j),
                "Supply a strictly positive swelling ratio J = V/V_dry.",
            ));
        }
        if self.source.trim().is_empty() {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "volume ratio J declaration requires a non-blank source (§12.3, §16.7)",
                "Record the swelling model or gravimetric/volumetric measurement source for J.",
            ));
        }
        Ok(())
    }
}

/// Direction of a reference ↔ current volume-basis transformation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeDirection {
    ReferenceToCurrent,
    CurrentToReference,
}

/// Scalar quantity class for `volume-basis-density-energy`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeQuantityKind {
    MassDensity,
    SpeciesConcentration,
    EnergyDensity,
}

/// Input to §12.3 reference ↔ current density / energy-density conversion.
#[derive(Clone, Debug, PartialEq)]
pub struct VolumeBasisScalarInput {
    pub quantity_kind: VolumeQuantityKind,
    pub direction: VolumeDirection,
    pub value: f64,
    /// `None` when `J` is unknown for a swollen state (refuses `FCHEM-ID-MISSING-AXIS`).
    pub volume_ratio: Option<VolumeRatioDecl>,
}

impl VolumeBasisScalarInput {
    pub fn validate(&self) -> Result<()> {
        if !self.value.is_finite() {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                "volume-basis density or energy-density value must be finite",
                "Supply a finite density, concentration, or energy density.",
            ));
        }
        if matches!(
            self.quantity_kind,
            VolumeQuantityKind::MassDensity | VolumeQuantityKind::SpeciesConcentration
        ) && self.value < 0.0
        {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!("density/concentration value {} cannot be negative", self.value),
                "Supply a non-negative density or concentration.",
            ));
        }
        if let Some(vr) = &self.volume_ratio {
            vr.validate()?;
        }
        Ok(())
    }
}

/// Output of §12.3 reference ↔ current density / energy-density conversion.
#[derive(Clone, Debug, PartialEq)]
pub struct VolumeBasisScalarOutput {
    pub converted_value: f64,
    pub j: f64,
    pub declarations: Vec<String>,
}

/// Convert mass density (`ρ = ρ₀/J`), concentration (`c_i = C_i/J`), or energy density (`ψ = Ψ/J`)
/// between dry reference and swollen current volume bases, preserving mass and energy (§12.3; BD-350.05).
pub fn convert_volume_basis_scalar(
    input: &VolumeBasisScalarInput,
) -> Result<VolumeBasisScalarOutput> {
    input.validate()?;
    let Some(vr) = &input.volume_ratio else {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            "volume-basis density/energy conversion refuses when volume ratio J is unknown for a swollen state (§12.3)",
            "Measure or solve J = V/V_dry (§16.7) and declare J with its source on the claim.",
        ));
    };
    let converted = match input.direction {
        VolumeDirection::ReferenceToCurrent => input.value / vr.j,
        VolumeDirection::CurrentToReference => input.value * vr.j,
    };
    if !converted.is_finite() {
        return Err(Refusal::new(
            RefusalCode::OutOfDomain,
            format!("volume-basis scalar conversion overflowed finite binary64 (got {converted})"),
            "Supply finite value and volume ratio J within representable binary64 range.",
        ));
    }
    Ok(VolumeBasisScalarOutput {
        converted_value: if converted == 0.0 { 0.0 } else { converted },
        j: vr.j,
        declarations: vec![
            format!("J={} (source: {})", vr.j, vr.source),
            format!("direction={:?}, quantity={:?}", input.direction, input.quantity_kind),
        ],
    })
}

/// Stress measure on each side of a reference ↔ current stress conversion (§12.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StressMeasure {
    /// First Piola-Kirchhoff (nominal) stress `P` (force per reference area).
    FirstPiolaKirchhoff,
    /// Cauchy (true) stress `σ` (force per current area).
    Cauchy,
}

/// What a caller offers to drive a reference ↔ current stress conversion.
#[derive(Clone, Debug, PartialEq)]
pub enum StressConversionOffer {
    /// Full deformation gradient `F` with `det F = J > 0` (the only physically valid route).
    DeformationGradient { f: Mat3, source: String },
    /// Planted/invalid scalar `J` rescaling (`σ = P / J`) offered in place of `F` — ALWAYS refused!
    ScalarJRescaling { j: f64 },
    /// Unknown deformation gradient `F` — ALWAYS refused!
    UnknownF,
}

/// Input to §12.3 reference ↔ current stress conversion (`σ = J⁻¹ P Fᵀ` / `P = J σ F⁻ᵀ`).
#[derive(Clone, Debug, PartialEq)]
pub struct StressConversionInput {
    pub from_measure: StressMeasure,
    pub to_measure: StressMeasure,
    pub stress: Mat3,
    pub offer: StressConversionOffer,
}

/// Output of §12.3 reference ↔ current stress conversion.
#[derive(Clone, Debug, PartialEq)]
pub struct StressConversionOutput {
    pub converted_stress: Mat3,
    pub det_f: f64,
    pub declarations: Vec<String>,
}

/// Convert between first Piola-Kirchhoff stress `P` and Cauchy stress `σ` using the full deformation
/// gradient `F`: `σ = J⁻¹ P Fᵀ` and `P = J σ F⁻ᵀ` (§12.3; BD-350.05).
///
/// Refuses when `F` is unknown (`FCHEM-ID-MISSING-AXIS`) or when a scalar `J` rescaling is offered
/// (`FCHEM-RUNG-SLOT-SEMANTICS`, `PD-411`).
pub fn convert_stress_volume_basis(input: &StressConversionInput) -> Result<StressConversionOutput> {
    input.stress.validate_finite("stress")?;
    if input.from_measure == input.to_measure {
        return Err(Refusal::new(
            RefusalCode::SlotSemantics,
            "stress volume-basis conversion requires distinct from_measure and to_measure",
            "Convert between FirstPiolaKirchhoff (reference) and Cauchy (current).",
        ));
    }
    let (f, source) = match &input.offer {
        StressConversionOffer::DeformationGradient { f, source } => {
            f.validate_finite("deformation gradient F")?;
            if source.trim().is_empty() {
                return Err(Refusal::new(
                    RefusalCode::MissingAxis,
                    "deformation gradient F requires a non-blank source",
                    "Record the kinematics source for F.",
                ));
            }
            (*f, source.as_str())
        }
        StressConversionOffer::ScalarJRescaling { j } => {
            return Err(Refusal::new(
                RefusalCode::SlotSemantics,
                format!(
                    "scalar J={j} rescaling of stress is forbidden: stress conversion requires the full \
                     deformation gradient F (sigma = J^-1 * P * F^T), never scalar J rescaling (§12.3; PD-411)"
                ),
                "Supply the full 3x3 deformation gradient F with det(F) > 0.",
            ));
        }
        StressConversionOffer::UnknownF => {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "reference <-> current stress conversion refuses when deformation gradient F is unknown (§12.3)",
                "Supply the full 3x3 deformation gradient F with det(F) > 0.",
            ));
        }
    };
    let det_f = f.det();
    if !det_f.is_finite() || det_f <= 1e-300 {
        return Err(Refusal::new(
            RefusalCode::OutOfDomain,
            format!("deformation gradient F must have well-conditioned det(F) > 1e-300, got {det_f}"),
            "Supply an orientation-preserving finite deformation gradient F with det(F) > 0.",
        ));
    }
    let converted = match (input.from_measure, input.to_measure) {
        (StressMeasure::FirstPiolaKirchhoff, StressMeasure::Cauchy) => {
            let sigma = input.stress.mat_mul(f.transpose()).scale(1.0 / det_f);
            sigma.validate_finite("converted Cauchy stress sigma")?;
            let asym = sigma.asymmetry_ratio();
            if !(asym.is_finite() && asym <= 1e-10) {
                return Err(Refusal::new(
                    RefusalCode::SlotSemantics,
                    format!(
                        "first Piola stress P violates balance of angular momentum P*F^T = F*P^T \
                         (Cauchy asymmetry ratio {asym:.3e} > 1e-10)"
                    ),
                    "Supply a physically balanced first Piola stress P = F*S with symmetric 2nd PK S.",
                ));
            }
            sigma.symmetric_part()
        }
        (StressMeasure::Cauchy, StressMeasure::FirstPiolaKirchhoff) => {
            let asym = input.stress.asymmetry_ratio();
            if !(asym.is_finite() && asym <= 1e-10) {
                return Err(Refusal::new(
                    RefusalCode::SlotSemantics,
                    format!(
                        "Cauchy stress sigma must be symmetric (asymmetry ratio {asym:.3e} > 1e-10)"
                    ),
                    "Supply a symmetric Cauchy stress tensor sigma.",
                ));
            }
            let f_inv_t = f
                .inverse()
                .ok_or_else(|| {
                    Refusal::new(
                        RefusalCode::OutOfDomain,
                        "deformation gradient F is singular",
                        "Supply an invertible deformation gradient F with det(F) > 0.",
                    )
                })?
                .transpose();
            let pk1 = input.stress.mat_mul(f_inv_t).scale(det_f);
            pk1.validate_finite("converted first Piola stress P")?;
            pk1
        }
        _ => unreachable!("checked above"),
    };
    Ok(StressConversionOutput {
        converted_stress: converted,
        det_f,
        declarations: vec![
            format!("F declared (det F = {det_f}, source: {source})"),
            format!(
                "stress measures: {:?} -> {:?}",
                input.from_measure, input.to_measure
            ),
        ],
    })
}

/// Power-conjugacy residual between reference `P : Ḟ` and current `J · σ : D` (§12.3, §12.7).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StressPowerCheck {
    pub reference_power: f64,
    pub current_power: f64,
    pub relative_error: f64,
}

/// Evaluate `P : Ḟ` against `J · σ : D` where `L = Ḟ F⁻¹` and `D = ½(L + Lᵀ)` (§12.7 G-RUNG-53).
pub fn check_stress_power_conjugacy(
    f: Mat3,
    f_dot: Mat3,
    p: Mat3,
    sigma: Mat3,
) -> Result<StressPowerCheck> {
    f.validate_finite("F")?;
    f_dot.validate_finite("F_dot")?;
    p.validate_finite("P")?;
    sigma.validate_finite("sigma")?;
    let j = f.det();
    if !j.is_finite() || j <= 0.0 {
        return Err(Refusal::new(
            RefusalCode::OutOfDomain,
            format!("det(F)={j} must be positive"),
            "Supply an orientation-preserving deformation gradient F.",
        ));
    }
    let f_inv = f.inverse().ok_or_else(|| {
        Refusal::new(
            RefusalCode::OutOfDomain,
            "F is singular in stress power check",
            "Supply an invertible deformation gradient F.",
        )
    })?;
    let l = f_dot.mat_mul(f_inv);
    let d = l.symmetric_part();
    let reference_power = p.frobenius_inner(f_dot);
    let current_power = j * sigma.frobenius_inner(d);
    let scale = reference_power.abs().max(current_power.abs()).max(1.0);
    let relative_error = (reference_power - current_power).abs() / scale;
    if !reference_power.is_finite() || !current_power.is_finite() || !relative_error.is_finite() {
        return Err(Refusal::new(
            RefusalCode::OutOfDomain,
            "stress power conjugacy check overflowed finite binary64",
            "Supply F, F_dot, P, sigma within representable binary64 range.",
        ));
    }
    Ok(StressPowerCheck {
        reference_power,
        current_power,
        relative_error,
    })
}

/// Input to §12.3 diffusive flux frame transformation A → B through partial specific volumes.
#[derive(Clone, Debug, PartialEq)]
pub struct FluxFrameConversionInput {
    pub from_frame: FluxFrame,
    pub to_frame: FluxFrame,
    /// Mass concentrations `c_i` in kg/m³ of current volume (`>= 0`, sum `ρ > 0`).
    pub mass_concentrations_kg_m3: Vec<f64>,
    /// Diffusive mass fluxes `j_i^A` in kg/(m²·s) relative to `from_frame`.
    pub fluxes_from_kg_m2_s: Vec<f64>,
    /// Partial specific volumes `v̄_i` in m³/kg (`None` refuses `FCHEM-ID-MISSING-AXIS`).
    pub partial_specific_volumes_m3_kg: Option<Vec<f64>>,
    /// Source of the partial specific volumes (must be non-blank).
    pub partial_volumes_source: Option<String>,
    /// Molar masses `M_i` in kg/mol (required when `from_frame` or `to_frame` is `FluxFrame::Molar`).
    pub molar_masses_kg_mol: Option<Vec<f64>>,
    /// Index of the polymer matrix species (required when `from_frame` or `to_frame` is `FluxFrame::Polymer`).
    pub polymer_species_index: Option<usize>,
}

/// Output of §12.3 diffusive flux frame transformation A → B.
#[derive(Clone, Debug, PartialEq)]
pub struct FluxFrameConversionOutput {
    pub fluxes_to_kg_m2_s: Vec<f64>,
    /// Reference-velocity shift `v^B - v^A` in m/s (`j_i^B = j_i^A - c_i (v^B - v^A)`).
    pub frame_velocity_shift_m_s: f64,
    pub declarations: Vec<String>,
}

fn frame_weights(
    frame: FluxFrame,
    c: &[f64],
    vbar: &[f64],
    molar_masses: Option<&[f64]>,
    polymer_idx: Option<usize>,
) -> Result<Vec<f64>> {
    match frame {
        FluxFrame::Volume => Ok(c.iter().zip(vbar).map(|(ci, vi)| ci * vi).collect()),
        FluxFrame::Mass => {
            let rho: f64 = c.iter().sum();
            Ok(c.iter().map(|ci| ci / rho).collect())
        }
        FluxFrame::Molar => {
            let Some(mm) = molar_masses else {
                return Err(Refusal::new(
                    RefusalCode::MissingAxis,
                    "molar flux frame transformation requires molar masses M_i",
                    "Supply positive finite molar_masses_kg_mol for every species.",
                ));
            };
            if mm.len() != c.len() || mm.iter().any(|m| !m.is_finite() || *m <= 0.0) {
                return Err(Refusal::new(
                    RefusalCode::OutOfDomain,
                    "molar_masses_kg_mol must match species count with finite positive values",
                    "Supply valid positive molar masses in kg/mol.",
                ));
            }
            let mol_conc: Vec<f64> = c.iter().zip(mm).map(|(ci, mi)| ci / mi).collect();
            let total_mol: f64 = mol_conc.iter().sum();
            if !total_mol.is_finite() || total_mol <= 0.0 {
                return Err(Refusal::new(
                    RefusalCode::OutOfDomain,
                    "total molar concentration must be positive",
                    "Supply positive species concentrations.",
                ));
            }
            Ok(mol_conc.into_iter().map(|n| n / total_mol).collect())
        }
        FluxFrame::Polymer => {
            let Some(idx) = polymer_idx else {
                return Err(Refusal::new(
                    RefusalCode::MissingAxis,
                    "polymer-fixed flux frame requires polymer_species_index",
                    "Identify which species index represents the polymer network.",
                ));
            };
            if idx >= c.len() || c[idx] <= 0.0 {
                return Err(Refusal::new(
                    RefusalCode::OutOfDomain,
                    format!("polymer_species_index={idx} is out of bounds or has zero concentration"),
                    "Point polymer_species_index to a present species with c_i > 0.",
                ));
            }
            let mut w = vec![0.0; c.len()];
            w[idx] = 1.0;
            Ok(w)
        }
    }
}

/// Transform diffusive mass fluxes `j_i^A` from `from_frame` to `to_frame` through partial specific
/// volumes `v̄_i` (§12.3; BD-350.05): `j_i^B = j_i^A - c_i · Σ_k (w_k^B / c_k) j_k^A`.
pub fn convert_flux_frame(input: &FluxFrameConversionInput) -> Result<FluxFrameConversionOutput> {
    if input.from_frame == input.to_frame {
        return Err(Refusal::new(
            RefusalCode::SlotSemantics,
            format!(
                "flux frame conversion requires distinct frames, got {:?} -> {:?}",
                input.from_frame, input.to_frame
            ),
            "Supply distinct from_frame and to_frame, or admit directly without conversion when frames match.",
        ));
    }
    let n = input.mass_concentrations_kg_m3.len();
    if n < 2 || input.fluxes_from_kg_m2_s.len() != n {
        return Err(Refusal::new(
            RefusalCode::OutOfDomain,
            "flux frame conversion requires at least 2 species with equal-length concentration and flux vectors",
            "Supply matching mass_concentrations_kg_m3 and fluxes_from_kg_m2_s of length >= 2.",
        ));
    }
    if input
        .mass_concentrations_kg_m3
        .iter()
        .any(|c| !c.is_finite() || *c < 0.0)
        || input.fluxes_from_kg_m2_s.iter().any(|j| !j.is_finite())
    {
        return Err(Refusal::new(
            RefusalCode::OutOfDomain,
            "concentrations must be finite non-negative and fluxes must be finite",
            "Supply valid finite concentrations and fluxes.",
        ));
    }
    let rho: f64 = input.mass_concentrations_kg_m3.iter().sum();
    if !rho.is_finite() || rho <= 0.0 {
        return Err(Refusal::new(
            RefusalCode::OutOfDomain,
            "total mass density rho = sum c_i must be strictly positive",
            "Supply non-empty mixture concentrations.",
        ));
    }
    let Some(vbar) = &input.partial_specific_volumes_m3_kg else {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            "flux frame transformation refuses when partial specific volumes are unknown (§12.3)",
            "Measure or declare partial specific volumes v_bar_i (m^3/kg) and their source.",
        ));
    };
    let source = match input.partial_volumes_source.as_deref() {
        Some(s) if !s.trim().is_empty() => s,
        _ => {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "flux frame transformation requires the source of the partial specific volumes (§12.3)",
                "Record partial_volumes_source on the conversion claim.",
            ));
        }
    };
    if vbar.len() != n || vbar.iter().any(|v| !v.is_finite() || *v <= 0.0) {
        return Err(Refusal::new(
            RefusalCode::OutOfDomain,
            "partial_specific_volumes_m3_kg must match species count with finite positive values",
            "Supply positive finite partial specific volumes for every species.",
        ));
    }
    let vol_sum: f64 = input
        .mass_concentrations_kg_m3
        .iter()
        .zip(vbar)
        .map(|(c, v)| c * v)
        .sum();
    if !(vol_sum.is_finite() && (vol_sum - 1.0).abs() <= 1e-11) {
        return Err(Refusal::new(
            RefusalCode::OutOfDomain,
            format!("partial specific volumes fail volume additivity sum(c_i * v_bar_i) = {vol_sum} != 1 (tol 1e-11)"),
            "Ensure mass concentrations and partial specific volumes satisfy sum(c_i * v_bar_i) = 1.",
        ));
    }

    // Verify input fluxes respect the declared from_frame constraint: sum_k (w_k^A / c_k) j_k^A == 0.
    let w_from = frame_weights(
        input.from_frame,
        &input.mass_concentrations_kg_m3,
        vbar,
        input.molar_masses_kg_mol.as_deref(),
        input.polymer_species_index,
    )?;
    let w_to = frame_weights(
        input.to_frame,
        &input.mass_concentrations_kg_m3,
        vbar,
        input.molar_masses_kg_mol.as_deref(),
        input.polymer_species_index,
    )?;

    let mut from_closure = 0.0;
    let mut flux_scale = 0.0_f64;
    for k in 0..n {
        let ck = input.mass_concentrations_kg_m3[k];
        let jk = input.fluxes_from_kg_m2_s[k];
        if ck > 0.0 {
            let term = (w_from[k] / ck) * jk;
            if !term.is_finite() {
                return Err(Refusal::new(
                    RefusalCode::OutOfDomain,
                    format!("species {k} flux-frame closure term overflowed finite binary64"),
                    "Supply well-conditioned finite concentrations and fluxes.",
                ));
            }
            from_closure += term;
            flux_scale = flux_scale.max(term.abs());
        } else if jk.abs() > 1e-15 {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!("species {k} has zero concentration but nonzero flux {jk}"),
                "Set flux to 0 for absent species.",
            ));
        }
    }
    if !(from_closure.is_finite()
        && flux_scale.is_finite()
        && from_closure.abs() <= 1e-9 * flux_scale.max(1.0))
    {
        return Err(Refusal::new(
            RefusalCode::SlotSemantics,
            format!(
                "input fluxes do not satisfy {:?}-frame closure sum(w_k^A / c_k * j_k^A) = {:.3e} != 0",
                input.from_frame, from_closure
            ),
            "Supply fluxes already referenced to `from_frame`.",
        ));
    }

    let mut shift = 0.0;
    for k in 0..n {
        let ck = input.mass_concentrations_kg_m3[k];
        if ck > 0.0 {
            shift += (w_to[k] / ck) * input.fluxes_from_kg_m2_s[k];
        }
    }
    if !shift.is_finite() {
        return Err(Refusal::new(
            RefusalCode::OutOfDomain,
            "flux frame velocity shift overflowed finite binary64",
            "Supply well-conditioned finite concentrations, partial specific volumes, and fluxes.",
        ));
    }
    let mut fluxes_to = Vec::with_capacity(n);
    for i in 0..n {
        let val = input.fluxes_from_kg_m2_s[i] - input.mass_concentrations_kg_m3[i] * shift;
        if !val.is_finite() {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!("transformed flux for species {i} overflowed finite binary64"),
                "Supply well-conditioned finite concentrations and fluxes.",
            ));
        }
        fluxes_to.push(if val == 0.0 { 0.0 } else { val });
    }

    Ok(FluxFrameConversionOutput {
        fluxes_to_kg_m2_s: fluxes_to,
        frame_velocity_shift_m_s: if shift == 0.0 { 0.0 } else { shift },
        declarations: vec![
            format!("flux_frame: {} -> {}", input.from_frame.as_str(), input.to_frame.as_str()),
            format!("partial_specific_volumes source: {source}"),
        ],
    })
}

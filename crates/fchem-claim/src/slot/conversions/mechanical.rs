//! Mechanical §12.3 conversion laws (BD-350.04; GF-56 mechanical arms; PD-156):
//!
//! 1. Elastic shear `G` → Young `E`: `E = 2G(1 + ν) = 9KG/(3K + G)`, with `E = 3G` only in the declared
//!    incompressible limit; missing `ν`/`K` refuses `FCHEM-ID-MISSING-AXIS`; anisotropic or cellular cards refuse
//!    `FCHEM-RUNG-SLOT-SEMANTICS`.
//! 2. Linear viscoelastic `G*(ω), K*(ω)` → `E*(ω)`: `E*(ω) = 9K*(ω)G*(ω)/(3K*(ω) + G*(ω))`, yielding a
//!    frequency-dependent complex `ν*(ω)`; a constant real `ν` is explicitly flagged as an assumption; absent
//!    both bulk response and `ν` assumption refuses `FCHEM-ID-MISSING-AXIS`.
//! 3. Plateau → equilibrium (`Plateau` → `Equilibrium`): carries ONLY the `Permanent` part (phantom/affine member
//!    plus trapped entanglements established by the declared trapping model such as Langley `T_e`, §15.2);
//!    temporary entanglements route into relaxing Prony branches; below gel (`p <= p_c`) or uncrosslinked melt
//!    yields exactly `0.0`.

use crate::refusal::{Refusal, RefusalCode, Result};

/// Material symmetry / architecture class for elastic shear → Young conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialClass {
    /// Homogeneous linear isotropic continuum solid (admitted by `shear-to-young-elastic`).
    IsotropicSolid,
    /// Anisotropic solid (refused by isotropic scalar shear → Young conversion).
    Anisotropic,
    /// Cellular / foam architecture (refused by homogeneous isotropic shear → Young conversion).
    Cellular,
}

/// Declared bulk closure for elastic `G` → `E` (§12.3 "Must declare: isotropy; ν or K as a model input").
#[derive(Clone, Debug, PartialEq)]
pub enum ElasticBulkClosure {
    /// Poisson ratio `-1.0 < nu <= 0.5` with its declared source.
    PoissonRatio { nu: f64, source: String },
    /// Bulk modulus `K > 0` (Pa) with its declared source.
    BulkModulus { k_pa: f64, source: String },
    /// Explicitly declared incompressible limit (`nu = 0.5`, `K -> +∞`, `E = 3G`).
    IncompressibleLimit { source: String },
}

impl ElasticBulkClosure {
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::PoissonRatio { nu, source } => {
                if !nu.is_finite() || *nu <= -1.0 || *nu > 0.5 {
                    return Err(Refusal::new(
                        RefusalCode::OutOfDomain,
                        format!("isotropic elastic Poisson ratio nu={nu} must satisfy -1 < nu <= 0.5"),
                        "Supply a thermodynamic isotropic Poisson ratio in (-1, 0.5].",
                    ));
                }
                if source.trim().is_empty() {
                    return Err(Refusal::new(
                        RefusalCode::MissingAxis,
                        "Poisson ratio declaration requires a non-blank source",
                        "Record the model or measurement source for nu on the claim.",
                    ));
                }
            }
            Self::BulkModulus { k_pa, source } => {
                if !k_pa.is_finite() || *k_pa <= 0.0 {
                    return Err(Refusal::new(
                        RefusalCode::OutOfDomain,
                        format!("isotropic bulk modulus K={k_pa} Pa must be finite and positive"),
                        "Supply a positive finite bulk modulus K in Pa.",
                    ));
                }
                if source.trim().is_empty() {
                    return Err(Refusal::new(
                        RefusalCode::MissingAxis,
                        "bulk modulus declaration requires a non-blank source",
                        "Record the model or measurement source for K on the claim.",
                    ));
                }
            }
            Self::IncompressibleLimit { source } => {
                if source.trim().is_empty() {
                    return Err(Refusal::new(
                        RefusalCode::MissingAxis,
                        "incompressible-limit declaration requires a non-blank source",
                        "Record the physical basis for assuming incompressibility (E = 3G).",
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Input to §12.3 elastic shear `G` → Young `E`.
#[derive(Clone, Debug, PartialEq)]
pub struct ElasticShearToYoungInput {
    pub shear_modulus_pa: f64,
    pub material_class: MaterialClass,
    pub bulk_closure: Option<ElasticBulkClosure>,
}

impl ElasticShearToYoungInput {
    pub fn validate(&self) -> Result<()> {
        if !self.shear_modulus_pa.is_finite() || self.shear_modulus_pa < 0.0 {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!(
                    "shear modulus G={} Pa must be finite and non-negative",
                    self.shear_modulus_pa
                ),
                "Supply a finite non-negative shear modulus in Pa.",
            ));
        }
        if let Some(closure) = &self.bulk_closure {
            closure.validate()?;
        }
        Ok(())
    }
}

/// Output of §12.3 elastic shear `G` → Young `E`.
#[derive(Clone, Debug, PartialEq)]
pub struct ElasticShearToYoungOutput {
    pub young_modulus_pa: f64,
    pub effective_nu: f64,
    pub incompressible_limit: bool,
    pub declarations: Vec<String>,
}

/// Convert isotropic elastic shear modulus `G` to Young's modulus `E` (§12.3; BD-350.04).
pub fn convert_shear_to_young_elastic(
    input: &ElasticShearToYoungInput,
) -> Result<ElasticShearToYoungOutput> {
    input.validate()?;
    match input.material_class {
        MaterialClass::IsotropicSolid => {}
        MaterialClass::Anisotropic => {
            return Err(Refusal::new(
                RefusalCode::SlotSemantics,
                "elastic shear G -> Young E conversion refuses an anisotropic material card (§12.3)",
                "Use the full oriented stiffness tensor slot with its AxisFrame (§12.2, S13).",
            ));
        }
        MaterialClass::Cellular => {
            return Err(Refusal::new(
                RefusalCode::SlotSemantics,
                "elastic shear G -> Young E conversion refuses a cellular-solid card (§12.3)",
                "Evaluate the cellular-solid law directly rather than homogeneous isotropic E = 2G(1 + nu).",
            ));
        }
    }
    let Some(closure) = &input.bulk_closure else {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            "elastic shear G -> Young E requires a declared Poisson ratio nu or bulk modulus K (§12.3)",
            "Measure or declare nu or K (e.g., ultrasonic/PVT bulk modulus or explicit incompressible limit) on the claim.",
        ));
    };
    let g = if input.shear_modulus_pa == 0.0 {
        0.0
    } else {
        input.shear_modulus_pa
    };
    match closure {
        ElasticBulkClosure::PoissonRatio { nu, source } => {
            let young = 2.0 * g * (1.0 + nu);
            if !young.is_finite() {
                return Err(Refusal::new(
                    RefusalCode::OutOfDomain,
                    format!("computed Young modulus E={young} overflowed finite binary64"),
                    "Supply shear modulus G within representable binary64 range.",
                ));
            }
            let incompressible = (*nu - 0.5).abs() <= 1e-15;
            Ok(ElasticShearToYoungOutput {
                young_modulus_pa: young,
                effective_nu: *nu,
                incompressible_limit: incompressible,
                declarations: vec![
                    "isotropy: homogeneous isotropic solid".to_owned(),
                    format!("nu={nu} (source: {source})"),
                ],
            })
        }
        ElasticBulkClosure::BulkModulus { k_pa, source } => {
            let (young, nu) = if *k_pa >= g {
                let r = g / *k_pa;
                let denom = 3.0 + r;
                ((9.0 * g) / denom, (3.0 - 2.0 * r) / (2.0 * denom))
            } else {
                let r = *k_pa / g;
                let denom = 3.0 * r + 1.0;
                ((9.0 * *k_pa) / denom, (3.0 * r - 2.0) / (2.0 * denom))
            };
            if !young.is_finite() || !nu.is_finite() {
                return Err(Refusal::new(
                    RefusalCode::OutOfDomain,
                    format!("computed elastic conversion (E={young}, nu={nu}) overflowed finite binary64"),
                    "Supply K and G within representable binary64 range.",
                ));
            }
            Ok(ElasticShearToYoungOutput {
                young_modulus_pa: young,
                effective_nu: nu,
                incompressible_limit: false,
                declarations: vec![
                    "isotropy: homogeneous isotropic solid".to_owned(),
                    format!("K={k_pa} Pa (source: {source})"),
                ],
            })
        }
        ElasticBulkClosure::IncompressibleLimit { source } => {
            let young = 3.0 * g;
            if !young.is_finite() {
                return Err(Refusal::new(
                    RefusalCode::OutOfDomain,
                    format!("computed Young modulus E={young} overflowed finite binary64"),
                    "Supply shear modulus G within representable binary64 range.",
                ));
            }
            Ok(ElasticShearToYoungOutput {
                young_modulus_pa: young,
                effective_nu: 0.5,
                incompressible_limit: true,
                declarations: vec![
                    "isotropy: homogeneous isotropic solid".to_owned(),
                    format!("incompressible limit E=3G (nu=0.5, source: {source})"),
                ],
            })
        }
    }
}

/// Complex dynamic modulus `M*(ω) = M'(ω) + i M''(ω)` in Pa.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComplexModulus {
    pub storage_pa: f64,
    pub loss_pa: f64,
}

impl ComplexModulus {
    pub fn validate(&self, name: &str) -> Result<()> {
        if !self.storage_pa.is_finite()
            || !self.loss_pa.is_finite()
            || self.storage_pa < 0.0
            || self.loss_pa < 0.0
        {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!(
                    "{name} storage ({}) and loss ({}) must be finite and non-negative",
                    self.storage_pa, self.loss_pa
                ),
                "Supply finite non-negative storage and loss moduli in Pa.",
            ));
        }
        Ok(())
    }

    fn mul_tuple(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
        (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
    }

    /// Smith's scaled complex division: avoids intermediate overflow across the full finite binary64 range.
    fn div_raw(num: (f64, f64), den: (f64, f64)) -> Option<(f64, f64)> {
        if !num.0.is_finite() || !num.1.is_finite() || !den.0.is_finite() || !den.1.is_finite() {
            return None;
        }
        let (re, im) = if den.0.abs() >= den.1.abs() {
            if den.0 == 0.0 {
                return None;
            }
            let r = den.1 / den.0;
            let d = den.0 + den.1 * r;
            if !d.is_finite() || d == 0.0 {
                return None;
            }
            ((num.0 + num.1 * r) / d, (num.1 - num.0 * r) / d)
        } else {
            let r = den.0 / den.1;
            let d = den.1 + den.0 * r;
            if !d.is_finite() || d == 0.0 {
                return None;
            }
            ((num.0 * r + num.1) / d, (num.1 * r - num.0) / d)
        };
        if re.is_finite() && im.is_finite() {
            Some((re, im))
        } else {
            None
        }
    }
}

/// Bulk response declaration for complex viscoelastic `G*(ω)` → `E*(ω)`.
#[derive(Clone, Debug, PartialEq)]
pub enum ComplexBulkResponse {
    /// Measured or authored complex bulk modulus `K*(ω)`.
    MeasuredOrAuthoredBulk {
        k_star: ComplexModulus,
        source: String,
    },
    /// Explicit constant real Poisson ratio assumption (flagged on the output per §12.3).
    ConstantRealNuAssumption { nu: f64, source: String },
}

impl ComplexBulkResponse {
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::MeasuredOrAuthoredBulk { k_star, source } => {
                k_star.validate("K*(omega)")?;
                if k_star.storage_pa == 0.0 && k_star.loss_pa == 0.0 {
                    return Err(Refusal::new(
                        RefusalCode::OutOfDomain,
                        "complex bulk modulus K*(omega) cannot be identically zero",
                        "Supply a non-zero measured or authored K*(omega).",
                    ));
                }
                if source.trim().is_empty() {
                    return Err(Refusal::new(
                        RefusalCode::MissingAxis,
                        "complex bulk response requires a non-blank source",
                        "Record the source of K*(omega) on the claim.",
                    ));
                }
            }
            Self::ConstantRealNuAssumption { nu, source } => {
                if !nu.is_finite() || *nu <= -1.0 || *nu > 0.5 {
                    return Err(Refusal::new(
                        RefusalCode::OutOfDomain,
                        format!("constant real nu={nu} must satisfy -1 < nu <= 0.5"),
                        "Supply a constant real Poisson ratio in (-1, 0.5].",
                    ));
                }
                if source.trim().is_empty() {
                    return Err(Refusal::new(
                        RefusalCode::MissingAxis,
                        "constant real nu assumption requires a non-blank source",
                        "Record the basis for the constant real nu assumption.",
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Input to §12.3 linear viscoelastic `G*(ω), K*(ω)` → `E*(ω)`.
#[derive(Clone, Debug, PartialEq)]
pub struct ComplexShearToYoungInput {
    pub omega_rad_s: f64,
    pub g_star: ComplexModulus,
    pub material_class: MaterialClass,
    pub bulk_response: Option<ComplexBulkResponse>,
}

impl ComplexShearToYoungInput {
    pub fn validate(&self) -> Result<()> {
        if !self.omega_rad_s.is_finite() || self.omega_rad_s <= 0.0 {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!("angular frequency omega={} rad/s must be finite and positive", self.omega_rad_s),
                "Supply a positive angular frequency in rad/s.",
            ));
        }
        self.g_star.validate("G*(omega)")?;
        if let Some(bulk) = &self.bulk_response {
            bulk.validate()?;
        }
        Ok(())
    }
}

/// Output of §12.3 linear viscoelastic `G*(ω), K*(ω)` → `E*(ω)`.
#[derive(Clone, Debug, PartialEq)]
pub struct ComplexShearToYoungOutput {
    pub omega_rad_s: f64,
    pub e_star: ComplexModulus,
    /// Frequency-dependent complex Poisson ratio `ν*(ω) = (ν', ν'')`.
    pub nu_star: (f64, f64),
    /// `true` when computed under a constant real `ν` assumption (must be flagged per §12.3).
    pub constant_real_nu_flagged: bool,
    pub declarations: Vec<String>,
}

/// Convert linear viscoelastic `G*(ω)` to `E*(ω) = 9 K*(ω) G*(ω) / (3 K*(ω) + G*(ω))` (§12.3; BD-350.04).
pub fn convert_complex_shear_to_young(
    input: &ComplexShearToYoungInput,
) -> Result<ComplexShearToYoungOutput> {
    input.validate()?;
    if input.material_class != MaterialClass::IsotropicSolid {
        return Err(Refusal::new(
            RefusalCode::SlotSemantics,
            "complex G*(omega) -> E*(omega) conversion requires an isotropic solid continuum (§12.3)",
            "Use an oriented tensor viscoelastic card for anisotropic or cellular materials.",
        ));
    }
    let Some(bulk) = &input.bulk_response else {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            "complex G*(omega) -> E*(omega) refuses without a measured/authored bulk response K*(omega) or an explicit constant real nu assumption (§12.3)",
            "Supply K*(omega) at each omega, or explicitly declare and flag a constant real nu assumption.",
        ));
    };
    match bulk {
        ComplexBulkResponse::MeasuredOrAuthoredBulk { k_star, source } => {
            // Scale by max(|K*|, |G*|) to avoid intermediate overflow in 3*K* + G* or K* * G*.
            let scale = k_star
                .storage_pa
                .abs()
                .max(k_star.loss_pa.abs())
                .max(input.g_star.storage_pa.abs())
                .max(input.g_star.loss_pa.abs());
            if !scale.is_finite() || scale <= 0.0 {
                return Err(Refusal::new(
                    RefusalCode::OutOfDomain,
                    "degenerate complex moduli K*(omega) and G*(omega)",
                    "Provide non-degenerate finite K*(omega) and G*(omega).",
                ));
            }
            let ks = (k_star.storage_pa / scale, k_star.loss_pa / scale);
            let gs = (input.g_star.storage_pa / scale, input.g_star.loss_pa / scale);
            let den_s = (3.0 * ks.0 + gs.0, 3.0 * ks.1 + gs.1);
            let k_mag = ks.0.abs().max(ks.1.abs());
            let g_mag = gs.0.abs().max(gs.1.abs());
            let (e_p, e_pp) = if k_mag >= g_mag {
                let ratio = ComplexModulus::div_raw(ks, den_s).ok_or_else(|| {
                    Refusal::new(
                        RefusalCode::OutOfDomain,
                        "degenerate or overflowing denominator 3K*(omega) + G*(omega)",
                        "Provide non-degenerate K*(omega) and G*(omega).",
                    )
                })?;
                let prod = ComplexModulus::mul_tuple(ratio, (input.g_star.storage_pa, input.g_star.loss_pa));
                (9.0 * prod.0, 9.0 * prod.1)
            } else {
                let ratio = ComplexModulus::div_raw(gs, den_s).ok_or_else(|| {
                    Refusal::new(
                        RefusalCode::OutOfDomain,
                        "degenerate or overflowing denominator 3K*(omega) + G*(omega)",
                        "Provide non-degenerate K*(omega) and G*(omega).",
                    )
                })?;
                let prod = ComplexModulus::mul_tuple(ratio, (k_star.storage_pa, k_star.loss_pa));
                (9.0 * prod.0, 9.0 * prod.1)
            };
            let num_nu_s = (3.0 * ks.0 - 2.0 * gs.0, 3.0 * ks.1 - 2.0 * gs.1);
            let nu_raw = ComplexModulus::div_raw(num_nu_s, den_s).ok_or_else(|| {
                Refusal::new(
                    RefusalCode::OutOfDomain,
                    "degenerate or overflowing complex Poisson ratio denominator 2(3K*(omega) + G*(omega))",
                    "Provide non-degenerate K*(omega) and G*(omega).",
                )
            })?;
            let nu_star = (0.5 * nu_raw.0, 0.5 * nu_raw.1);
            if !e_p.is_finite() || !e_pp.is_finite() || !nu_star.0.is_finite() || !nu_star.1.is_finite() {
                return Err(Refusal::new(
                    RefusalCode::OutOfDomain,
                    "complex viscoelastic conversion overflowed finite binary64",
                    "Supply K*(omega) and G*(omega) within representable binary64 range.",
                ));
            }
            Ok(ComplexShearToYoungOutput {
                omega_rad_s: input.omega_rad_s,
                e_star: ComplexModulus {
                    storage_pa: e_p,
                    loss_pa: e_pp,
                },
                nu_star,
                constant_real_nu_flagged: false,
                declarations: vec![
                    format!("omega={} rad/s", input.omega_rad_s),
                    format!("K*(omega) bulk response (source: {source})"),
                ],
            })
        }
        ComplexBulkResponse::ConstantRealNuAssumption { nu, source } => {
            let factor = 2.0 * (1.0 + nu);
            let e_p = factor * input.g_star.storage_pa;
            let e_pp = factor * input.g_star.loss_pa;
            if !e_p.is_finite() || !e_pp.is_finite() {
                return Err(Refusal::new(
                    RefusalCode::OutOfDomain,
                    "complex viscoelastic conversion under constant real nu overflowed finite binary64",
                    "Supply G*(omega) within representable binary64 range.",
                ));
            }
            Ok(ComplexShearToYoungOutput {
                omega_rad_s: input.omega_rad_s,
                e_star: ComplexModulus {
                    storage_pa: e_p,
                    loss_pa: e_pp,
                },
                nu_star: (*nu, 0.0),
                constant_real_nu_flagged: true,
                declarations: vec![
                    format!("omega={} rad/s", input.omega_rad_s),
                    format!("ASSUMPTION FLAGGED: constant real nu={nu} (source: {source})"),
                ],
            })
        }
    }
}

/// Gelation / network state for §12.3 `plateau-to-equilibrium`.
#[derive(Clone, Debug, PartialEq)]
pub enum GelState {
    /// Uncrosslinked melt carrying an entanglement plateau `G_N` (`e_inf = 0` exactly).
    UncrosslinkedMelt { plateau_g_n_pa: f64 },
    /// Pre-gel reacting mixture (`conversion_p <= gel_point_p_c`; equilibrium modulus is `0` exactly).
    BelowGel {
        conversion_p: f64,
        gel_point_p_c: f64,
        plateau_g_n_pa: f64,
    },
    /// Gelled permanent network (`conversion_p > gel_point_p_c`) with separated permanent, trapped, and
    /// temporary entanglement parts (§12.3, §15.2).
    AboveGel {
        conversion_p: f64,
        gel_point_p_c: f64,
        permanent_network_pa: f64,
        trapped_entanglement_pa: f64,
        temporary_entanglement_pa: f64,
        trapping_model: String,
    },
}

impl GelState {
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::UncrosslinkedMelt { plateau_g_n_pa } => {
                if !plateau_g_n_pa.is_finite() || *plateau_g_n_pa < 0.0 {
                    return Err(Refusal::new(
                        RefusalCode::OutOfDomain,
                        "melt plateau modulus G_N must be finite and non-negative",
                        "Provide a finite non-negative entanglement plateau modulus G_N.",
                    ));
                }
            }
            Self::BelowGel {
                conversion_p,
                gel_point_p_c,
                plateau_g_n_pa,
            } => {
                if !conversion_p.is_finite()
                    || !gel_point_p_c.is_finite()
                    || !plateau_g_n_pa.is_finite()
                    || !(0.0..=1.0).contains(conversion_p)
                    || !(0.0..=1.0).contains(gel_point_p_c)
                    || *plateau_g_n_pa < 0.0
                {
                    return Err(Refusal::new(
                        RefusalCode::OutOfDomain,
                        "below-gel state requires p, p_c in [0, 1] and finite G_N >= 0",
                        "Provide valid conversion and gel-point fractions in [0, 1].",
                    ));
                }
                if *conversion_p > *gel_point_p_c {
                    return Err(Refusal::new(
                        RefusalCode::SlotSemantics,
                        format!("BelowGel declared with p={conversion_p} > p_c={gel_point_p_c}"),
                        "Use GelState::AboveGel when p > p_c.",
                    ));
                }
            }
            Self::AboveGel {
                conversion_p,
                gel_point_p_c,
                permanent_network_pa,
                trapped_entanglement_pa,
                temporary_entanglement_pa,
                trapping_model,
            } => {
                for (name, v) in [
                    ("permanent_network_pa", *permanent_network_pa),
                    ("trapped_entanglement_pa", *trapped_entanglement_pa),
                    ("temporary_entanglement_pa", *temporary_entanglement_pa),
                ] {
                    if !v.is_finite() || v < 0.0 {
                        return Err(Refusal::new(
                            RefusalCode::OutOfDomain,
                            format!("{name}={v} must be finite and non-negative"),
                            "Supply finite non-negative shear modulus components in Pa.",
                        ));
                    }
                }
                if !conversion_p.is_finite()
                    || !gel_point_p_c.is_finite()
                    || !(0.0..=1.0).contains(conversion_p)
                    || !(0.0..=1.0).contains(gel_point_p_c)
                    || *conversion_p <= *gel_point_p_c
                {
                    return Err(Refusal::new(
                        RefusalCode::SlotSemantics,
                        format!(
                            "AboveGel requires 0 <= p_c < p <= 1, got p={conversion_p}, p_c={gel_point_p_c}"
                        ),
                        "Below or at gel (p <= p_c) the equilibrium permanent modulus is exactly 0.",
                    ));
                }
                if trapping_model.trim().is_empty() {
                    return Err(Refusal::new(
                        RefusalCode::MissingAxis,
                        "plateau-to-equilibrium above gel requires a declared trapping model (§12.3, §15.2)",
                        "Declare the trapping model (e.g., Langley T_e or 'none:phantom-only').",
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Input to §12.3 `plateau-to-equilibrium`.
#[derive(Clone, Debug, PartialEq)]
pub struct PlateauToEquilibriumInput {
    pub gel_state: GelState,
}

/// Output of §12.3 `plateau-to-equilibrium`.
#[derive(Clone, Debug, PartialEq)]
pub struct PlateauToEquilibriumOutput {
    /// Permanent equilibrium shear modulus `G_inf` (`0.0` below gel or for an uncrosslinked melt).
    pub equilibrium_permanent_g_pa: f64,
    /// Temporary entanglement contribution routed into relaxing Prony branches (never into `e_inf`).
    pub relaxing_prony_g_pa: f64,
    pub declarations: Vec<String>,
}

/// Extract ONLY the permanent equilibrium shear part from a plateau modulus (§12.3; BD-350.04; PD-156).
pub fn convert_plateau_to_equilibrium(
    input: &PlateauToEquilibriumInput,
) -> Result<PlateauToEquilibriumOutput> {
    input.gel_state.validate()?;
    match &input.gel_state {
        GelState::UncrosslinkedMelt { plateau_g_n_pa } => Ok(PlateauToEquilibriumOutput {
            equilibrium_permanent_g_pa: 0.0,
            relaxing_prony_g_pa: if *plateau_g_n_pa == 0.0 {
                0.0
            } else {
                *plateau_g_n_pa
            },
            declarations: vec![
                "gel_state: uncrosslinked melt (equilibrium part is exactly 0)".to_owned(),
                format!("temporary entanglement G_N={plateau_g_n_pa} Pa routed to relaxing Prony branches"),
            ],
        }),
        GelState::BelowGel {
            conversion_p,
            gel_point_p_c,
            plateau_g_n_pa,
        } => Ok(PlateauToEquilibriumOutput {
            equilibrium_permanent_g_pa: 0.0,
            relaxing_prony_g_pa: if *plateau_g_n_pa == 0.0 {
                0.0
            } else {
                *plateau_g_n_pa
            },
            declarations: vec![
                format!("gel_state: below gel p={conversion_p} <= p_c={gel_point_p_c} (equilibrium part is exactly 0)"),
                format!("relaxing plateau {plateau_g_n_pa} Pa routed to Prony branches"),
            ],
        }),
        GelState::AboveGel {
            conversion_p,
            gel_point_p_c,
            permanent_network_pa,
            trapped_entanglement_pa,
            temporary_entanglement_pa,
            trapping_model,
        } => {
            let eq = permanent_network_pa + trapped_entanglement_pa;
            if !eq.is_finite() {
                return Err(Refusal::new(
                    RefusalCode::OutOfDomain,
                    "sum of permanent and trapped equilibrium modulus overflowed finite binary64",
                    "Supply network modulus components within representable binary64 range.",
                ));
            }
            Ok(PlateauToEquilibriumOutput {
                equilibrium_permanent_g_pa: if eq == 0.0 { 0.0 } else { eq },
                relaxing_prony_g_pa: if *temporary_entanglement_pa == 0.0 {
                    0.0
                } else {
                    *temporary_entanglement_pa
                },
                declarations: vec![
                    format!("gel_state: above gel p={conversion_p} > p_c={gel_point_p_c}"),
                    format!("trapping_model: {trapping_model}"),
                    format!(
                        "permanent={permanent_network_pa} Pa + trapped={trapped_entanglement_pa} Pa; \
                         temporary={temporary_entanglement_pa} Pa routed to relaxing Prony branches"
                    ),
                ],
            })
        }
    }
}

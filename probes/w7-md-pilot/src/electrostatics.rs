//! All-atom `erfc`-damped real-space Coulomb and full reciprocal-space Ewald electrostatics
//! with explicit scheme declaration and probe-configuration round-tripping (`BD-188.02`;
//! §17.1 Long range; §21.2 X-B2-1).
//!
//! # Unit Convention
//!
//! Every electrostatic formula is parameterized by an explicit `coulomb_constant`:
//! - All-atom OpenFF Sage convention: `COULOMB_KCAL_A_PER_E2 = 332.06371329919216 kcal·Å/(mol·e²)`,
//!   lengths in Å, charges in `e`, energies in `kcal/mol`, forces in `kcal/(mol·Å)`.
//! - X-B2-1 reduced-unit verification: `coulomb_constant = 1.0`.
//!
//! # No Implicit Electrostatics
//!
//! A probe configuration MUST declare an explicit [`ElectrostaticsScheme`] (either periodic
//! [`ElectrostaticsScheme::Ewald`], an explicit [`ElectrostaticsScheme::DampedCutoff`], or
//! [`ElectrostaticsScheme::DirectIsolated`] for isolated SE(3) verification). Passing `None`
//! is rejected before any calculation starts (`BD-188.02`).

#![forbid(unsafe_code)]

use std::f64::consts::{FRAC_2_SQRT_PI, PI};
use std::fmt;

use crate::b3;

/// Exact CODATA Coulomb constant `e² N_A / (4 π ε₀ · 4184 · 10⁻¹⁰)` in `kcal·Å / (mol·e²)`.
pub const COULOMB_KCAL_A_PER_E2: f64 = 332.063_713_299_192_16;

/// Maximum Ewald integer wavevector cutoff `k_max` permitted in validation (prevents `i32`
/// overflow and runaway cubic wavevector grids).
pub const MAX_EWALD_K_MAX: u32 = 4096;

/// `1 / sqrt(pi)`.
const INV_SQRT_PI: f64 = 0.5 * FRAC_2_SQRT_PI;

/// Explicitly declared electrostatics method (`BD-188.02`; §17.1 Long range).
///
/// The reciprocal method or cutoff scheme is never inferred implicitly; whatever variant is
/// chosen is serialized into the probe configuration and read back unchanged for `BD-189`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ElectrostaticsScheme {
    /// Full periodic Ewald summation: `erfc(alpha * r) / r` real-space pairs within `real_cutoff`
    /// plus exact reciprocal-space `k`-vector sum up to `|n|^2 <= k_max^2`, self-energy
    /// `-(alpha / sqrt(pi)) * sum q_i^2`, neutralizing background, and excluded/1-4 reciprocal
    /// subtractions `-(1 - s) * erf(alpha * r) / r`.
    Ewald {
        alpha: f64,
        real_cutoff: f64,
        k_max: u32,
        coulomb_constant: f64,
    },
    /// Declared damped real-space cutoff scheme (no reciprocal sum; `erfc(alpha * r) / r`
    /// optionally shifted to zero at `real_cutoff`).
    DampedCutoff {
        alpha: f64,
        real_cutoff: f64,
        shifted_potential: bool,
        coulomb_constant: f64,
    },
    /// Exact unscreened direct Coulomb (`k_e * q_i * q_j / r`) for isolated non-periodic systems.
    DirectIsolated {
        coulomb_constant: f64,
    },
}

impl ElectrostaticsScheme {
    /// Canonical scheme identifier written into probe configurations and §56.0 logs.
    #[must_use]
    pub const fn scheme_name(&self) -> &'static str {
        match self {
            Self::Ewald { .. } => "ewald-explicit-recip",
            Self::DampedCutoff { .. } => "damped-cutoff-erfc",
            Self::DirectIsolated { .. } => "direct-isolated",
        }
    }

    /// Coulomb constant in the active unit convention.
    #[must_use]
    pub const fn coulomb_constant(&self) -> f64 {
        match *self {
            Self::Ewald { coulomb_constant, .. }
            | Self::DampedCutoff { coulomb_constant, .. }
            | Self::DirectIsolated { coulomb_constant } => coulomb_constant,
        }
    }

    /// Validate all numerical parameters of the declared electrostatics scheme.
    pub fn validate(&self) -> Result<(), ElectrostaticsError> {
        match *self {
            Self::Ewald {
                alpha,
                real_cutoff,
                k_max,
                coulomb_constant,
            } => {
                if !alpha.is_finite() || alpha <= 0.0 {
                    return Err(ElectrostaticsError::InvalidParameter(format!(
                        "Ewald alpha={alpha} must be positive and finite"
                    )));
                }
                if !real_cutoff.is_finite() || real_cutoff <= 0.0 {
                    return Err(ElectrostaticsError::InvalidParameter(format!(
                        "Ewald real_cutoff={real_cutoff} must be positive and finite"
                    )));
                }
                if k_max == 0 || k_max > MAX_EWALD_K_MAX {
                    return Err(ElectrostaticsError::InvalidParameter(format!(
                        "Ewald k_max={k_max} must be in 1..={MAX_EWALD_K_MAX} (reciprocal part declared)"
                    )));
                }
                if !coulomb_constant.is_finite() || coulomb_constant <= 0.0 {
                    return Err(ElectrostaticsError::InvalidParameter(format!(
                        "Ewald coulomb_constant={coulomb_constant} must be positive and finite"
                    )));
                }
            }
            Self::DampedCutoff {
                alpha,
                real_cutoff,
                shifted_potential: _,
                coulomb_constant,
            } => {
                if !alpha.is_finite() || alpha <= 0.0 {
                    return Err(ElectrostaticsError::InvalidParameter(format!(
                        "DampedCutoff alpha={alpha} must be positive and finite"
                    )));
                }
                if !real_cutoff.is_finite() || real_cutoff <= 0.0 {
                    return Err(ElectrostaticsError::InvalidParameter(format!(
                        "DampedCutoff real_cutoff={real_cutoff} must be positive and finite"
                    )));
                }
                if !coulomb_constant.is_finite() || coulomb_constant <= 0.0 {
                    return Err(ElectrostaticsError::InvalidParameter(format!(
                        "DampedCutoff coulomb_constant={coulomb_constant} must be positive and finite"
                    )));
                }
            }
            Self::DirectIsolated { coulomb_constant } => {
                if !coulomb_constant.is_finite() || coulomb_constant <= 0.0 {
                    return Err(ElectrostaticsError::InvalidParameter(format!(
                        "DirectIsolated coulomb_constant={coulomb_constant} must be positive and finite"
                    )));
                }
            }
        }
        Ok(())
    }
}

/// Errors validating or parsing declared electrostatics configurations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ElectrostaticsError {
    /// Configuration omitted electrostatics scheme (`None` or missing key); refused fail-closed.
    UndeclaredScheme,
    /// Invalid numerical parameter (non-positive alpha, cutoff, k_max, or coulomb_constant).
    InvalidParameter(String),
    /// Parse error round-tripping a probe configuration.
    ConfigParse(String),
}

impl fmt::Display for ElectrostaticsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UndeclaredScheme => f.write_str(
                "electrostatics scheme undeclared (BD-188.02; §17.1 Long range): configuration must declare an explicit reciprocal part or cutoff scheme",
            ),
            Self::InvalidParameter(msg) => write!(f, "invalid electrostatics parameter: {msg}"),
            Self::ConfigParse(msg) => write!(f, "probe electrostatics config parse error: {msg}"),
        }
    }
}

impl std::error::Error for ElectrostaticsError {}

/// Declared all-atom probe configuration that round-trips cleanly for `BD-189` (`BD-188.02`, `.05`, `.07`).
#[derive(Clone, Debug, PartialEq)]
pub struct AllAtomProbeConfig {
    /// Declared force-field identifier (dev-only OpenFF Sage subset in `BD-188`).
    pub force_field_id: String,
    /// Numeric precision declared in the probe configuration (`"f64"`).
    pub precision: String,
    /// Declared electrostatics scheme (mandatory; never omitted).
    pub electrostatics: ElectrostaticsScheme,
    /// Declared C1 deterministic reduction algorithm name (`BD-188.05`).
    pub c1_algorithm: String,
    /// Declared NVE timestep in AKMA units (`1 AKMA = 48.88821291 fs`), marked as chosen (`BD-188.07`).
    pub timestep_akma: f64,
    /// Declared bond constraint mode (`"none"` in `BD-188.07`, marked as chosen).
    pub bond_constraints: String,
    /// Declared NVE relative energy-drift bound, marked as chosen (`BD-188.07`).
    pub drift_bound: f64,
    /// Declared NVE drift estimator description, marked as chosen (`BD-188.07`).
    pub drift_estimator: String,
}

/// Unvalidated builder specification for [`AllAtomProbeConfig`].
#[derive(Clone, Debug, PartialEq)]
pub struct AllAtomProbeConfigSpec {
    pub force_field_id: String,
    pub precision: String,
    pub electrostatics: Option<ElectrostaticsScheme>,
    pub c1_algorithm: String,
    pub timestep_akma: f64,
    pub bond_constraints: String,
    pub drift_bound: f64,
    pub drift_estimator: String,
}

impl AllAtomProbeConfig {
    /// Build and validate a probe configuration, rejecting an undeclared (`None`) electrostatics scheme.
    pub fn try_new(spec: AllAtomProbeConfigSpec) -> Result<Self, ElectrostaticsError> {
        let scheme = spec.electrostatics.ok_or(ElectrostaticsError::UndeclaredScheme)?;
        scheme.validate()?;
        if !spec.timestep_akma.is_finite() || spec.timestep_akma <= 0.0 {
            return Err(ElectrostaticsError::InvalidParameter(format!(
                "timestep_akma={} must be positive and finite",
                spec.timestep_akma
            )));
        }
        if !spec.drift_bound.is_finite() || spec.drift_bound <= 0.0 {
            return Err(ElectrostaticsError::InvalidParameter(format!(
                "drift_bound={} must be positive and finite",
                spec.drift_bound
            )));
        }
        Ok(Self {
            force_field_id: spec.force_field_id,
            precision: spec.precision,
            electrostatics: scheme,
            c1_algorithm: spec.c1_algorithm,
            timestep_akma: spec.timestep_akma,
            bond_constraints: spec.bond_constraints,
            drift_bound: spec.drift_bound,
            drift_estimator: spec.drift_estimator,
        })
    }

    /// Serialize this probe configuration into canonical TOML text for `BD-189` handoff.
    #[must_use]
    pub fn to_toml(&self) -> String {
        let mut out = String::new();
        out.push_str("# Declared w7-md-pilot all-atom probe configuration (BD-188.02/.05/.07)\n");
        out.push_str("[probe]\n");
        out.push_str(&format!("force_field_id = {:?}\n", self.force_field_id));
        out.push_str(&format!("precision = {:?}\n", self.precision));
        out.push_str(&format!("c1_algorithm = {:?}\n", self.c1_algorithm));
        out.push_str(&format!("timestep_akma = {:.17e}\n", self.timestep_akma));
        out.push_str(&format!("bond_constraints = {:?}\n", self.bond_constraints));
        out.push_str(&format!("drift_bound = {:.17e}\n", self.drift_bound));
        out.push_str(&format!("drift_estimator = {:?}\n", self.drift_estimator));
        out.push_str("\n[electrostatics]\n");
        out.push_str(&format!("scheme = {:?}\n", self.electrostatics.scheme_name()));
        match self.electrostatics {
            ElectrostaticsScheme::Ewald {
                alpha,
                real_cutoff,
                k_max,
                coulomb_constant,
            } => {
                out.push_str(&format!("alpha = {:.17e}\n", alpha));
                out.push_str(&format!("real_cutoff = {:.17e}\n", real_cutoff));
                out.push_str(&format!("k_max = {k_max}\n"));
                out.push_str(&format!("coulomb_constant = {:.17e}\n", coulomb_constant));
            }
            ElectrostaticsScheme::DampedCutoff {
                alpha,
                real_cutoff,
                shifted_potential,
                coulomb_constant,
            } => {
                out.push_str(&format!("alpha = {:.17e}\n", alpha));
                out.push_str(&format!("real_cutoff = {:.17e}\n", real_cutoff));
                out.push_str(&format!("shifted_potential = {shifted_potential}\n"));
                out.push_str(&format!("coulomb_constant = {:.17e}\n", coulomb_constant));
            }
            ElectrostaticsScheme::DirectIsolated { coulomb_constant } => {
                out.push_str(&format!("coulomb_constant = {:.17e}\n", coulomb_constant));
            }
        }
        out
    }

    /// Parse a probe configuration back from canonical TOML text, rejecting any missing scheme.
    pub fn from_toml(raw: &str) -> Result<Self, ElectrostaticsError> {
        let mut section = String::new();
        let mut force_field_id = None;
        let mut precision = None;
        let mut c1_algorithm = None;
        let mut timestep_akma = None;
        let mut bond_constraints = None;
        let mut drift_bound = None;
        let mut drift_estimator = None;

        let mut scheme_name = None;
        let mut alpha = None;
        let mut real_cutoff = None;
        let mut k_max = None;
        let mut shifted_potential = None;
        let mut coulomb_constant = None;

        for (idx, raw_line) in raw.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_owned();
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                return Err(ElectrostaticsError::ConfigParse(format!(
                    "line {}: expected `key = value`",
                    idx + 1
                )));
            };
            let key = k.trim();
            let val = v.trim();
            match (section.as_str(), key) {
                ("probe", "force_field_id") => force_field_id = Some(unquote(val, idx + 1)?),
                ("probe", "precision") => precision = Some(unquote(val, idx + 1)?),
                ("probe", "c1_algorithm") => c1_algorithm = Some(unquote(val, idx + 1)?),
                ("probe", "timestep_akma") => timestep_akma = Some(parse_f64(val, key, idx + 1)?),
                ("probe", "bond_constraints") => bond_constraints = Some(unquote(val, idx + 1)?),
                ("probe", "drift_bound") => drift_bound = Some(parse_f64(val, key, idx + 1)?),
                ("probe", "drift_estimator") => drift_estimator = Some(unquote(val, idx + 1)?),
                ("electrostatics", "scheme") => scheme_name = Some(unquote(val, idx + 1)?),
                ("electrostatics", "alpha") => alpha = Some(parse_f64(val, key, idx + 1)?),
                ("electrostatics", "real_cutoff") => {
                    real_cutoff = Some(parse_f64(val, key, idx + 1)?)
                }
                ("electrostatics", "k_max") => {
                    let parsed = val.parse::<u32>().map_err(|e| {
                        ElectrostaticsError::ConfigParse(format!(
                            "line {}: invalid u32 k_max `{val}`: {e}",
                            idx + 1
                        ))
                    })?;
                    k_max = Some(parsed);
                }
                ("electrostatics", "shifted_potential") => {
                    let parsed = val.parse::<bool>().map_err(|e| {
                        ElectrostaticsError::ConfigParse(format!(
                            "line {}: invalid bool shifted_potential `{val}`: {e}",
                            idx + 1
                        ))
                    })?;
                    shifted_potential = Some(parsed);
                }
                ("electrostatics", "coulomb_constant") => {
                    coulomb_constant = Some(parse_f64(val, key, idx + 1)?)
                }
                _ => {
                    return Err(ElectrostaticsError::ConfigParse(format!(
                        "line {}: unknown key `[{section}].{key}`",
                        idx + 1
                    )));
                }
            }
        }

        let Some(scheme_str) = scheme_name else {
            return Err(ElectrostaticsError::UndeclaredScheme);
        };
        let scheme = match scheme_str.as_str() {
            "ewald-explicit-recip" => ElectrostaticsScheme::Ewald {
                alpha: req(alpha, "electrostatics.alpha")?,
                real_cutoff: req(real_cutoff, "electrostatics.real_cutoff")?,
                k_max: req(k_max, "electrostatics.k_max")?,
                coulomb_constant: req(coulomb_constant, "electrostatics.coulomb_constant")?,
            },
            "damped-cutoff-erfc" => ElectrostaticsScheme::DampedCutoff {
                alpha: req(alpha, "electrostatics.alpha")?,
                real_cutoff: req(real_cutoff, "electrostatics.real_cutoff")?,
                shifted_potential: req(shifted_potential, "electrostatics.shifted_potential")?,
                coulomb_constant: req(coulomb_constant, "electrostatics.coulomb_constant")?,
            },
            "direct-isolated" => ElectrostaticsScheme::DirectIsolated {
                coulomb_constant: req(coulomb_constant, "electrostatics.coulomb_constant")?,
            },
            other => {
                return Err(ElectrostaticsError::ConfigParse(format!(
                    "unsupported electrostatics scheme `{other}`"
                )));
            }
        };

        Self::try_new(AllAtomProbeConfigSpec {
            force_field_id: req(force_field_id, "probe.force_field_id")?,
            precision: req(precision, "probe.precision")?,
            electrostatics: Some(scheme),
            c1_algorithm: req(c1_algorithm, "probe.c1_algorithm")?,
            timestep_akma: req(timestep_akma, "probe.timestep_akma")?,
            bond_constraints: req(bond_constraints, "probe.bond_constraints")?,
            drift_bound: req(drift_bound, "probe.drift_bound")?,
            drift_estimator: req(drift_estimator, "probe.drift_estimator")?,
        })
    }

    /// Deterministic BLAKE3 digest of this canonical probe configuration.
    #[must_use]
    pub fn blake3_digest(&self) -> String {
        b3::digest(self.to_toml().as_bytes())
    }
}

/// Full `f64` machine-precision complementary error function `erfc(x)` for `x >= 0`
/// (relative accuracy `< 1e-15` across all `x >= 0`, pure std Rust, zero external crates).
///
/// Uses:
/// - For `0 <= x < 1.5`: all-positive Kummer series `erf(x) = (2/sqrt(pi)) * x * exp(-x^2) *
///   sum_{n>=0} (2 x^2)^n / (2n+1)!!` (zero alternating cancellation) and `erfc(x) = 1 - erf(x)`.
/// - For `x >= 1.5`: Laplace's all-positive continued fraction (DLMF 7.9.3) evaluated via
///   modified Lentz iteration: `erfc(x) = (exp(-x^2) / sqrt(pi)) / (x + (1/2)/(x + (2/2)/(x + ...)))`.
#[must_use]
pub fn erfc_exact(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x < 0.0 {
        return 2.0 - erfc_exact(-x);
    }
    if x == 0.0 {
        return 1.0;
    }
    if x > 27.5 {
        // exp(-27.5^2) < 1e-328, strictly underflows f64.
        return 0.0;
    }
    if x < 1.5 {
        let two_x2 = 2.0 * x * x;
        let mut term = 1.0;
        let mut sum = 1.0;
        let mut n = 1usize;
        while n <= 80 {
            term *= two_x2 / ((2 * n + 1) as f64);
            sum += term;
            if term <= 1e-16 * sum {
                break;
            }
            n += 1;
        }
        let erf_x = FRAC_2_SQRT_PI * x * (-x * x).exp() * sum;
        (1.0 - erf_x).max(0.0)
    } else {
        // Modified Lentz evaluation of F(x) = 1 / (x + a1 / (x + a2 / (x + ...))), a_k = k / 2.
        const TINY: f64 = 1e-300;
        let mut f = x;
        let mut c = f;
        let mut d = 0.0;
        for k in 1..=120 {
            let a_k = 0.5 * (k as f64);
            d = x + a_k * d;
            if d.abs() < TINY {
                d = TINY;
            }
            c = x + a_k / c;
            if c.abs() < TINY {
                c = TINY;
            }
            d = 1.0 / d;
            let delta = c * d;
            f *= delta;
            if (delta - 1.0).abs() < 1e-16 {
                break;
            }
        }
        ((-x * x).exp() * INV_SQRT_PI) / f
    }
}

/// Exact error function `erf(x) = 1 - erfc_exact(x)` with zero cancellation near `x = 0`.
#[must_use]
pub fn erf_exact(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x < 0.0 {
        return -erf_exact(-x);
    }
    if x < 1.5 {
        let two_x2 = 2.0 * x * x;
        let mut term = 1.0;
        let mut sum = 1.0;
        for n in 1..=80 {
            term *= two_x2 / ((2 * n + 1) as f64);
            sum += term;
            if term <= 1e-16 * sum {
                break;
            }
        }
        FRAC_2_SQRT_PI * x * (-x * x).exp() * sum
    } else {
        1.0 - erfc_exact(x)
    }
}

/// Abramowitz & Stegun 7.1.26 `erfc(x)` approximation matching the X-B2-1 timing kernel
/// (`probes/w7-md-pilot/timing/src/lib.rs`, max error `< 1.5e-7`).
#[inline]
#[must_use]
pub fn erfc_as7126(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let poly = t
        * (0.254_829_592
            + t * (-0.284_496_736
                + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
    poly * (-x * x).exp()
}

/// `erfc`-damped real-space Coulomb pair energy `u(r)` and scalar force factor
/// `f_over_r = -(1/r) dU/dr` (`BD-188.02`; X-B2-1 form).
///
/// The force on atom `i` from atom `j` is `F_ij = f_over_r * (r_i - r_j)` and `F_ji = -F_ij`.
#[inline]
#[must_use]
pub fn erfc_real_pair_energy_and_f_over_r(
    r2: f64,
    qi_qj: f64,
    alpha: f64,
    rc: f64,
    shifted_potential: bool,
    coulomb_constant: f64,
) -> (f64, f64) {
    if r2 <= 0.0 || r2 >= rc * rc || qi_qj == 0.0 {
        return (0.0, 0.0);
    }
    let r = r2.sqrt();
    let inv_r = 1.0 / r;
    let inv_r2 = 1.0 / r2;
    let ar = alpha * r;
    let erfc_ar = erfc_exact(ar);
    let exp_term = FRAC_2_SQRT_PI * alpha * (-ar * ar).exp();
    let mut u = coulomb_constant * qi_qj * erfc_ar * inv_r;
    if shifted_potential {
        let u_rc = coulomb_constant * qi_qj * erfc_exact(alpha * rc) / rc;
        u -= u_rc;
    }
    let f_over_r = coulomb_constant * qi_qj * (erfc_ar * inv_r + exp_term) * inv_r2;
    (u, f_over_r)
}

/// Ewald real-space adjustment for a bonded excluded (`scale = 0.0`) or 1-4 scaled (`scale = s_14`)
/// pair `(i, j)` under periodic Ewald summation:
///
/// `U(r) = k_e * q_i * q_j * (scale - erf(alpha * r)) / r`
/// `f_over_r = k_e * q_i * q_j * ((scale - erf(alpha * r)) / r + (2 alpha / sqrt(pi)) * exp(-alpha^2 r^2)) / r^2`
///
/// When added to the full reciprocal-space sum (which contributes `+k_e q_i q_j erf(alpha * r) / r`
/// for every pair), the total electrostatic interaction equals `scale * k_e * q_i * q_j / r`
/// identically for every `alpha > 0`.
#[inline]
#[must_use]
pub fn ewald_scaled_or_excluded_pair_energy_and_f_over_r(
    r2: f64,
    qi_qj: f64,
    scale: f64,
    alpha: f64,
    coulomb_constant: f64,
) -> (f64, f64) {
    if qi_qj == 0.0 || r2 <= 0.0 {
        return (0.0, 0.0);
    }
    let r = r2.sqrt();
    let inv_r = 1.0 / r;
    let inv_r2 = 1.0 / r2;
    let ar = alpha * r;
    let erf_ar = erf_exact(ar);
    let diff = scale - erf_ar;
    let exp_term = FRAC_2_SQRT_PI * alpha * (-ar * ar).exp();
    let u = coulomb_constant * qi_qj * diff * inv_r;
    let f_over_r = coulomb_constant * qi_qj * (diff * inv_r + exp_term) * inv_r2;
    (u, f_over_r)
}

/// Direct unscreened Coulomb pair energy `k_e * q_i * q_j * scale / r` and `f_over_r`
/// for isolated (non-periodic) systems.
#[inline]
#[must_use]
pub fn direct_coulomb_pair_energy_and_f_over_r(
    r2: f64,
    qi_qj: f64,
    scale: f64,
    coulomb_constant: f64,
) -> (f64, f64) {
    if qi_qj == 0.0 || scale == 0.0 || r2 <= 0.0 {
        return (0.0, 0.0);
    }
    let r = r2.sqrt();
    let u = coulomb_constant * scale * qi_qj / r;
    let f_over_r = u / r2;
    (u, f_over_r)
}

/// Precomputed canonical half-space reciprocal wavevector `k` and weight `A(k)` for periodic Ewald.
#[derive(Clone, Copy, Debug)]
pub struct ReciprocalWavevector {
    pub k: [f64; 3],
    /// `k_e * (4 * pi / (V * |k|^2)) * exp(-|k|^2 / (4 * alpha^2))` (includes half-space factor 2).
    pub weight_ke: f64,
}

/// Generate the canonical deterministic list of half-space reciprocal wavevectors
/// `0 < n_x^2 + n_y^2 + n_z^2 <= k_max^2` for orthorhombic box `box_dims`.
#[must_use]
pub fn build_ewald_wavevectors(
    box_dims: [f64; 3],
    alpha: f64,
    k_max: u32,
    coulomb_constant: f64,
) -> Vec<ReciprocalWavevector> {
    assert!(
        box_dims.iter().all(|&l| l.is_finite() && l > 0.0),
        "build_ewald_wavevectors requires positive finite box_dims, got {box_dims:?}"
    );
    assert!(
        alpha.is_finite() && alpha > 0.0,
        "build_ewald_wavevectors requires positive finite alpha, got {alpha}"
    );
    assert!(
        k_max <= MAX_EWALD_K_MAX,
        "build_ewald_wavevectors k_max={k_max} exceeds MAX_EWALD_K_MAX={MAX_EWALD_K_MAX}"
    );
    let volume = box_dims[0] * box_dims[1] * box_dims[2];
    let kmax_i = i64::from(k_max);
    let kmax_sq = kmax_i * kmax_i;
    let two_pi = 2.0 * PI;
    let inv_4alpha2 = 1.0 / (4.0 * alpha * alpha);
    let prefactor = coulomb_constant * 4.0 * PI / volume;

    let mut vecs = Vec::new();
    for nx in 0..=kmax_i {
        let ny_start = if nx == 0 { 0 } else { -kmax_i };
        for ny in ny_start..=kmax_i {
            let nz_start = if nx == 0 && ny == 0 { 1 } else { -kmax_i };
            for nz in nz_start..=kmax_i {
                let n2 = nx * nx + ny * ny + nz * nz;
                if n2 == 0 || n2 > kmax_sq {
                    continue;
                }
                let kx = two_pi * (nx as f64) / box_dims[0];
                let ky = two_pi * (ny as f64) / box_dims[1];
                let kz = two_pi * (nz as f64) / box_dims[2];
                let k2 = kx * kx + ky * ky + kz * kz;
                let weight_ke = prefactor * (-k2 * inv_4alpha2).exp() / k2;
                vecs.push(ReciprocalWavevector {
                    k: [kx, ky, kz],
                    weight_ke,
                });
            }
        }
    }
    vecs
}

/// Result of evaluating the periodic Ewald reciprocal, self, and background electrostatic terms.
#[derive(Clone, Debug)]
pub struct EwaldReciprocalEvaluation {
    pub u_recip: f64,
    pub u_self: f64,
    pub u_background: f64,
    pub forces: Vec<[f64; 3]>,
}

/// Evaluate exact periodic Ewald reciprocal-space energy & forces plus self-energy and
/// neutralizing background energy (`BD-188.02`).
///
/// Uses canonical half-space wavevector order so the result is deterministic and satisfies
/// exact Newton's third law `sum_i F_i == 0` to floating-point rounding.
#[must_use]
pub fn evaluate_ewald_reciprocal(
    positions: &[[f64; 3]],
    charges: &[f64],
    box_dims: [f64; 3],
    alpha: f64,
    k_max: u32,
    coulomb_constant: f64,
) -> EwaldReciprocalEvaluation {
    let wavevectors = build_ewald_wavevectors(box_dims, alpha, k_max, coulomb_constant);
    evaluate_ewald_reciprocal_with_wavevectors(
        positions,
        charges,
        box_dims,
        alpha,
        coulomb_constant,
        &wavevectors,
    )
}

/// Evaluate periodic Ewald reciprocal, self, and background energies/forces using a precomputed
/// canonical wavevector table (avoids rebuilding wavevectors on every MD step).
#[must_use]
pub fn evaluate_ewald_reciprocal_with_wavevectors(
    positions: &[[f64; 3]],
    charges: &[f64],
    box_dims: [f64; 3],
    alpha: f64,
    coulomb_constant: f64,
    wavevectors: &[ReciprocalWavevector],
) -> EwaldReciprocalEvaluation {
    assert_eq!(
        positions.len(),
        charges.len(),
        "evaluate_ewald_reciprocal: positions.len() ({}) != charges.len() ({})",
        positions.len(),
        charges.len()
    );
    assert!(
        box_dims.iter().all(|&l| l.is_finite() && l > 0.0),
        "evaluate_ewald_reciprocal requires positive finite box_dims, got {box_dims:?}"
    );
    assert!(
        alpha.is_finite() && alpha > 0.0,
        "evaluate_ewald_reciprocal requires positive finite alpha, got {alpha}"
    );
    let n = positions.len();
    let mut forces = vec![[0.0; 3]; n];

    let mut u_recip = 0.0;
    for wv in wavevectors {
        let [kx, ky, kz] = wv.k;
        let mut s_re = 0.0;
        let mut s_im = 0.0;
        for i in 0..n {
            let qi = charges[i];
            if qi == 0.0 {
                continue;
            }
            let r = positions[i];
            let kr = kx * r[0] + ky * r[1] + kz * r[2];
            let (sin_kr, cos_kr) = kr.sin_cos();
            s_re += qi * cos_kr;
            s_im += qi * sin_kr;
        }
        u_recip += wv.weight_ke * (s_re * s_re + s_im * s_im);
        let two_w = 2.0 * wv.weight_ke;
        for i in 0..n {
            let qi = charges[i];
            if qi == 0.0 {
                continue;
            }
            let r = positions[i];
            let kr = kx * r[0] + ky * r[1] + kz * r[2];
            let (sin_kr, cos_kr) = kr.sin_cos();
            let coeff = two_w * qi * (s_re * sin_kr - s_im * cos_kr);
            forces[i][0] += coeff * kx;
            forces[i][1] += coeff * ky;
            forces[i][2] += coeff * kz;
        }
    }

    let mut q2_sum = 0.0;
    let mut q_sum = 0.0;
    for &q in charges {
        q2_sum += q * q;
        q_sum += q;
    }
    let u_self = -coulomb_constant * (alpha * INV_SQRT_PI) * q2_sum;
    let volume = box_dims[0] * box_dims[1] * box_dims[2];
    let u_background = -coulomb_constant * (PI / (2.0 * alpha * alpha * volume)) * (q_sum * q_sum);

    EwaldReciprocalEvaluation {
        u_recip,
        u_self,
        u_background,
        forces,
    }
}

pub(crate) fn unquote_toml_string(val: &str) -> Result<String, String> {
    if val.len() < 2 || !val.starts_with('"') || !val.ends_with('"') {
        return Err(format!("expected quoted string, got `{val}`"));
    }
    let inner = &val[1..val.len() - 1];
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                let Some(esc) = chars.next() else {
                    return Err(format!("dangling backslash in quoted string `{val}`"));
                };
                match esc {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    other => {
                        return Err(format!(
                            "unsupported escape `\\{other}` in quoted string `{val}`"
                        ));
                    }
                }
            }
            '"' => {
                return Err(format!("unescaped quote inside string `{val}`"));
            }
            other => out.push(other),
        }
    }
    Ok(out)
}

fn unquote(val: &str, line: usize) -> Result<String, ElectrostaticsError> {
    unquote_toml_string(val)
        .map_err(|msg| ElectrostaticsError::ConfigParse(format!("line {line}: {msg}")))
}

fn parse_f64(val: &str, key: &str, line: usize) -> Result<f64, ElectrostaticsError> {
    val.parse::<f64>().map_err(|e| {
        ElectrostaticsError::ConfigParse(format!("line {line}: invalid f64 {key} `{val}`: {e}"))
    })
}

fn req<T>(opt: Option<T>, field: &str) -> Result<T, ElectrostaticsError> {
    opt.ok_or_else(|| ElectrostaticsError::ConfigParse(format!("missing required key `{field}`")))
}

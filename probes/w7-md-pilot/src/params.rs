//! TraPPE-UA dev-only parameter loader and `INV-RUNG-15` licence admission gate (`BD-119.01`).
//!
//! Parameters are accepted only with an explicit [`ParameterProvenance`]. Under `OPEN-OWN-13(a)`
//! and `D-012`, TraPPE-UA stays a dev-only test fixture (`dev_only = true`), never packed into
//! `fchem-packs` and never shipped. Any non-dev / shipped path refuses `FCHEM-RUNG-LICENCE`.
//! Because the W7 pilot has no Coulomb term (`BD-119.02`), any parameter set carrying non-zero
//! partial charges is rejected at load time and never silently stripped.

#![forbid(unsafe_code)]

use std::fmt;
use std::path::Path;

use crate::b3;

/// Canonical refusal code for parameter sets lacking licence admission on a shipped path (§29.6).
pub const REFUSAL_RUNG_LICENCE: &str = "FCHEM-RUNG-LICENCE";

/// Required epistemic label on every dev-fixture verification receipt (`BD-119.01`, `BD-119.10`).
pub const VERIFICATION_ONLY_LABEL: &str = "verification only";

/// Execution context for parameter-set admission (`INV-RUNG-15`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecutionPath {
    /// Unit, property, or liveness verification path inside `probes/w7-md-pilot/`.
    TestVerification,
    /// Any shipped or production path outside dev-only test fixtures.
    ShippedProduction,
}

impl fmt::Display for ExecutionPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TestVerification => f.write_str("test-verification"),
            Self::ShippedProduction => f.write_str("shipped-production"),
        }
    }
}

/// Provenance tag carried by every parameter set offered to the pilot engine (`BD-119.01`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParameterProvenance {
    /// Dev-only test fixture (e.g., TraPPE-UA under `D-012` / `OPEN-OWN-13(a)`).
    DevFixture {
        /// Explicit flag confirming the fixture is marked dev-only in its header.
        dev_only: bool,
        /// Full bibliographic citation for the parameter values.
        citation: String,
    },
    /// Claimed `fchem-packs` licence admission (unsupported in the off-graph probe by design).
    FchemPacksAdmission {
        pack_id: String,
        licence_admission: Option<String>,
    },
    /// Parameter set with no provenance or licence admission.
    Unlicensed,
}

impl ParameterProvenance {
    /// Short human-readable tag name for error messages and logs.
    #[must_use]
    pub const fn tag_name(&self) -> &'static str {
        match self {
            Self::DevFixture { .. } => "DevFixture",
            Self::FchemPacksAdmission { .. } => "FchemPacksAdmission",
            Self::Unlicensed => "Unlicensed",
        }
    }
}

/// Nonbonded united-atom Lennard-Jones 12-6 site parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UaSiteParams {
    /// Site mass in atomic mass units (amu).
    pub mass_amu: f64,
    /// Lennard-Jones collision diameter `sigma` in Angstrom.
    pub sigma_angstrom: f64,
    /// Lennard-Jones well depth `epsilon / k_B` in Kelvin.
    pub epsilon_k: f64,
    /// Partial charge in elementary charges (MUST be `0.0`; Coulomb is absent in W7).
    pub charge_e: f64,
}

/// Minimal flexible harmonic bond parameters: `U(r) = 0.5 * k_b * (r - r0)^2`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HarmonicBondParams {
    pub r0_angstrom: f64,
    pub k_b_k_per_a2: f64,
}

/// Harmonic angle parameters: `U(theta) = 0.5 * k_theta * (theta - theta0)^2`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HarmonicAngleParams {
    pub theta0_deg: f64,
    pub k_theta_k_per_rad2: f64,
}

impl HarmonicAngleParams {
    /// Equilibrium angle `theta0` in radians.
    #[must_use]
    pub fn theta0_rad(&self) -> f64 {
        self.theta0_deg.to_radians()
    }
}

/// Ryckaert–Bellemans torsion parameters:
/// `U_RB(psi) = sum_{n=0..5} c[n] * (cos psi)^n`, where `psi = phi - pi` (`cos psi = -cos phi`,
/// `psi = 0` at trans minimum).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RyckaertBellemansParams {
    pub c_k: [f64; 6],
}

/// Complete TraPPE-UA n-alkane force-field parameter set.
#[derive(Clone, Debug, PartialEq)]
pub struct TraPpeUaParams {
    pub name: String,
    pub provenance: ParameterProvenance,
    pub receipt_label: String,
    pub licence_posture: String,
    pub combining_rule: String,
    pub exclusions: String,
    pub source_blake3: String,
    pub ch3: UaSiteParams,
    pub ch2: UaSiteParams,
    pub bond: HarmonicBondParams,
    pub angle: HarmonicAngleParams,
    pub torsion_rb: RyckaertBellemansParams,
}

/// Verification receipt emitted when running a dev-only fixture (`INV-RUNG-15`; `BD-119.01`).
///
/// Carries no colour, no grant, feeds no slot, and is explicitly ineligible for `G-RUNG-15`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationReceipt {
    pub parameter_set: String,
    pub parameter_blake3: String,
    pub provenance_tag: String,
    pub citation: String,
    pub receipt_text: String,
    pub tail_convention: Option<String>,
    pub colour: Option<String>,
    pub grants: Vec<String>,
    pub feeds_slot: bool,
    pub eligible_for_g_rung_15: bool,
}

/// Error returned while loading or admitting a parameter set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParamError {
    Io(String),
    Parse(String),
    /// `INV-RUNG-15`: parameter set without valid licence admission on a non-dev / shipped path.
    LicenceRefusal {
        code: &'static str,
        parameter_set: String,
        provenance_tag: String,
        path: ExecutionPath,
        reason: String,
    },
    /// `BD-119.02`: W7 pilot has no Coulomb term; non-zero partial charges are rejected at load.
    ChargedSiteUnsupported {
        site: String,
        charge_e: String,
    },
}

impl ParamError {
    /// Canonical `FCHEM-<AREA>-<CODE>` refusal string if this error is a refusal.
    #[must_use]
    pub const fn refusal_code(&self) -> Option<&'static str> {
        match self {
            Self::LicenceRefusal { code, .. } => Some(code),
            Self::Io(_) | Self::Parse(_) | Self::ChargedSiteUnsupported { .. } => None,
        }
    }
}

impl fmt::Display for ParamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(msg) => write!(f, "parameter fixture I/O error: {msg}"),
            Self::Parse(msg) => write!(f, "parameter fixture parse error: {msg}"),
            Self::LicenceRefusal {
                code,
                parameter_set,
                provenance_tag,
                path,
                reason,
            } => write!(
                f,
                "{code}: parameter_set=`{parameter_set}` provenance=`{provenance_tag}` path=`{path}`: {reason}"
            ),
            Self::ChargedSiteUnsupported { site, charge_e } => write!(
                f,
                "Coulomb unsupported in W7 pilot: site `{site}` carries non-zero charge_e={charge_e} (never silently dropped)"
            ),
        }
    }
}

impl std::error::Error for ParamError {}

/// Check `INV-RUNG-15` parameter admission for `params` on `path`.
///
/// The off-graph probe (`probes/w7-md-pilot/`) has no `fchem-packs` admitted-pack path at all
/// (`BD-119.01` step 4 default), so EVERY `ExecutionPath::ShippedProduction` call refuses
/// `FCHEM-RUNG-LICENCE`. On `ExecutionPath::TestVerification`, only a `DevFixture` flagged
/// `dev_only = true` with a non-empty citation is admitted, emitting a `"verification only"`
/// receipt with `colour = None`, `grants = []`, `feeds_slot = false`, and
/// `eligible_for_g_rung_15 = false`.
pub fn admit_parameters(
    params: &TraPpeUaParams,
    path: ExecutionPath,
    tail_convention: Option<&str>,
) -> Result<VerificationReceipt, ParamError> {
    if params.ch3.charge_e != 0.0 {
        return Err(ParamError::ChargedSiteUnsupported {
            site: "CH3".to_owned(),
            charge_e: format!("{}", params.ch3.charge_e),
        });
    }
    if params.ch2.charge_e != 0.0 {
        return Err(ParamError::ChargedSiteUnsupported {
            site: "CH2".to_owned(),
            charge_e: format!("{}", params.ch2.charge_e),
        });
    }

    match (&params.provenance, path) {
        (
            ParameterProvenance::DevFixture {
                dev_only: true,
                citation,
            },
            ExecutionPath::TestVerification,
        ) => {
            if citation.trim().is_empty() {
                Err(ParamError::LicenceRefusal {
                    code: REFUSAL_RUNG_LICENCE,
                    parameter_set: params.name.clone(),
                    provenance_tag: params.provenance.tag_name().to_owned(),
                    path,
                    reason: "DevFixture is missing required source citation (INV-RUNG-15)".to_owned(),
                })
            } else {
                Ok(VerificationReceipt {
                    parameter_set: params.name.clone(),
                    parameter_blake3: params.source_blake3.clone(),
                    provenance_tag: params.provenance.tag_name().to_owned(),
                    citation: citation.clone(),
                    receipt_text: VERIFICATION_ONLY_LABEL.to_owned(),
                    tail_convention: tail_convention.map(str::to_owned),
                    colour: None,
                    grants: Vec::new(),
                    feeds_slot: false,
                    eligible_for_g_rung_15: false,
                })
            }
        }
        (ParameterProvenance::DevFixture { dev_only: false, .. }, _) => {
            Err(ParamError::LicenceRefusal {
                code: REFUSAL_RUNG_LICENCE,
                parameter_set: params.name.clone(),
                provenance_tag: params.provenance.tag_name().to_owned(),
                path,
                reason: "DevFixture is missing required dev_only=true flag (INV-RUNG-15)".to_owned(),
            })
        }
        (ParameterProvenance::DevFixture { .. }, ExecutionPath::ShippedProduction) => {
            Err(ParamError::LicenceRefusal {
                code: REFUSAL_RUNG_LICENCE,
                parameter_set: params.name.clone(),
                provenance_tag: params.provenance.tag_name().to_owned(),
                path,
                reason: "TraPPE-UA dev-only fixture cannot run on a shipped/production path (INV-RUNG-15; D-012; OPEN-OWN-13)".to_owned(),
            })
        }
        (
            ParameterProvenance::FchemPacksAdmission {
                pack_id,
                licence_admission,
            },
            _,
        ) => Err(ParamError::LicenceRefusal {
            code: REFUSAL_RUNG_LICENCE,
            parameter_set: params.name.clone(),
            provenance_tag: params.provenance.tag_name().to_owned(),
            path,
            reason: format!(
                "off-graph probe has no fchem-packs admitted-pack path (pack_id=`{pack_id}`, admission={licence_admission:?}; INV-RUNG-15)"
            ),
        }),
        (ParameterProvenance::Unlicensed, _) => Err(ParamError::LicenceRefusal {
            code: REFUSAL_RUNG_LICENCE,
            parameter_set: params.name.clone(),
            provenance_tag: params.provenance.tag_name().to_owned(),
            path,
            reason: "parameter set lacks licence admission and is not a dev-only fixture (INV-RUNG-15)".to_owned(),
        }),
    }
}

impl TraPpeUaParams {
    /// Load a TraPPE-UA TOML fixture from disk.
    pub fn load_from_file(path: &Path) -> Result<Self, ParamError> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| ParamError::Io(format!("{}: {e}", path.display())))?;
        Self::parse_toml(&raw)
    }

    /// Parse a TraPPE-UA TOML fixture string using pure-std parsing (zero external crates).
    pub fn parse_toml(raw: &str) -> Result<Self, ParamError> {
        let source_blake3 = b3::digest(raw.as_bytes());
        let mut section = String::new();
        let mut kv = std::collections::BTreeMap::<(String, String), String>::new();

        for (idx, line) in raw.lines().enumerate() {
            let trimmed = strip_toml_comment(line).trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(inner) = trimmed.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                section = inner.trim().to_owned();
                continue;
            }
            let Some((k, v)) = trimmed.split_once('=') else {
                return Err(ParamError::Parse(format!(
                    "line {}: expected `key = value`, got `{trimmed}`",
                    idx + 1
                )));
            };
            kv.insert((section.clone(), k.trim().to_owned()), v.trim().to_owned());
        }

        let req_str = |sec: &str, key: &str| -> Result<String, ParamError> {
            let raw_v = kv
                .get(&(sec.to_owned(), key.to_owned()))
                .ok_or_else(|| ParamError::Parse(format!("missing [{sec}].{key}")))?;
            parse_toml_string(raw_v)
                .ok_or_else(|| ParamError::Parse(format!("[{sec}].{key} must be a quoted string")))
        };
        let req_bool = |sec: &str, key: &str| -> Result<bool, ParamError> {
            let raw_v = kv
                .get(&(sec.to_owned(), key.to_owned()))
                .ok_or_else(|| ParamError::Parse(format!("missing [{sec}].{key}")))?;
            match raw_v.as_str() {
                "true" => Ok(true),
                "false" => Ok(false),
                other => Err(ParamError::Parse(format!(
                    "[{sec}].{key} must be boolean, got `{other}`"
                ))),
            }
        };
        let req_f64 = |sec: &str, key: &str| -> Result<f64, ParamError> {
            let raw_v = kv
                .get(&(sec.to_owned(), key.to_owned()))
                .ok_or_else(|| ParamError::Parse(format!("missing [{sec}].{key}")))?;
            let val: f64 = raw_v
                .parse()
                .map_err(|e| ParamError::Parse(format!("[{sec}].{key} invalid f64 `{raw_v}`: {e}")))?;
            if !val.is_finite() {
                return Err(ParamError::Parse(format!("[{sec}].{key} must be finite")));
            }
            Ok(val)
        };

        let name = req_str("meta", "name")?;
        let provenance_tag = req_str("meta", "provenance")?;
        let dev_only = req_bool("meta", "dev_only")?;
        let shippable = req_bool("meta", "shippable")?;
        if shippable {
            return Err(ParamError::LicenceRefusal {
                code: REFUSAL_RUNG_LICENCE,
                parameter_set: name,
                provenance_tag,
                path: ExecutionPath::ShippedProduction,
                reason: "TraPPE-UA fixture cannot set shippable=true (INV-RUNG-15; D-012)".to_owned(),
            });
        }
        let receipt_label = req_str("meta", "receipt_label")?;
        if receipt_label != VERIFICATION_ONLY_LABEL {
            return Err(ParamError::Parse(format!(
                "[meta].receipt_label must be `{VERIFICATION_ONLY_LABEL}`, got `{receipt_label}`"
            )));
        }
        let licence_posture = req_str("meta", "licence_posture")?;
        let citation = req_str("meta", "citation")?;
        let combining_rule = req_str("meta", "combining_rule")?;
        let exclusions = req_str("meta", "exclusions")?;
        let coulomb = req_str("meta", "coulomb")?;
        if coulomb != "none" {
            return Err(ParamError::ChargedSiteUnsupported {
                site: "meta.coulomb".to_owned(),
                charge_e: coulomb,
            });
        }

        let provenance = match provenance_tag.as_str() {
            "DevFixture" => ParameterProvenance::DevFixture { dev_only, citation },
            "Unlicensed" => ParameterProvenance::Unlicensed,
            "FchemPacksAdmission" => ParameterProvenance::FchemPacksAdmission {
                pack_id: name.clone(),
                licence_admission: None,
            },
            other => {
                return Err(ParamError::Parse(format!(
                    "unknown [meta].provenance `{other}`"
                )));
            }
        };

        let parse_site = |sec: &str, label: &str| -> Result<UaSiteParams, ParamError> {
            let mass_amu = req_f64(sec, "mass_amu")?;
            let sigma_angstrom = req_f64(sec, "sigma_angstrom")?;
            let epsilon_k = req_f64(sec, "epsilon_k")?;
            let charge_e = req_f64(sec, "charge_e")?;
            if mass_amu <= 0.0 || sigma_angstrom <= 0.0 || epsilon_k < 0.0 {
                return Err(ParamError::Parse(format!(
                    "[{sec}] requires positive mass/sigma and non-negative epsilon"
                )));
            }
            if charge_e != 0.0 {
                return Err(ParamError::ChargedSiteUnsupported {
                    site: label.to_owned(),
                    charge_e: format!("{charge_e}"),
                });
            }
            Ok(UaSiteParams {
                mass_amu,
                sigma_angstrom,
                epsilon_k,
                charge_e,
            })
        };

        let ch3 = parse_site("site.CH3", "CH3")?;
        let ch2 = parse_site("site.CH2", "CH2")?;

        let bond = HarmonicBondParams {
            r0_angstrom: req_f64("bond", "r0_angstrom")?,
            k_b_k_per_a2: req_f64("bond", "k_b_k_per_a2")?,
        };
        if bond.r0_angstrom <= 0.0 || bond.k_b_k_per_a2 < 0.0 {
            return Err(ParamError::Parse(
                "[bond] requires r0_angstrom > 0 and k_b_k_per_a2 >= 0".to_owned(),
            ));
        }
        let angle = HarmonicAngleParams {
            theta0_deg: req_f64("angle", "theta0_deg")?,
            k_theta_k_per_rad2: req_f64("angle", "k_theta_k_per_rad2")?,
        };
        if !(0.0 < angle.theta0_deg && angle.theta0_deg < 180.0) || angle.k_theta_k_per_rad2 < 0.0 {
            return Err(ParamError::Parse(
                "[angle] requires 0 < theta0_deg < 180 and k_theta >= 0".to_owned(),
            ));
        }
        let torsion_rb = RyckaertBellemansParams {
            c_k: [
                req_f64("torsion_rb", "c0_k")?,
                req_f64("torsion_rb", "c1_k")?,
                req_f64("torsion_rb", "c2_k")?,
                req_f64("torsion_rb", "c3_k")?,
                req_f64("torsion_rb", "c4_k")?,
                req_f64("torsion_rb", "c5_k")?,
            ],
        };

        Ok(Self {
            name,
            provenance,
            receipt_label,
            licence_posture,
            combining_rule,
            exclusions,
            source_blake3,
            ch3,
            ch2,
            bond,
            angle,
            torsion_rb,
        })
    }

    /// Lorentz–Berthelot mixed `(sigma, epsilon)` between two site parameter structs.
    #[must_use]
    pub fn lorentz_berthelot(a: UaSiteParams, b: UaSiteParams) -> (f64, f64) {
        let sigma = 0.5 * (a.sigma_angstrom + b.sigma_angstrom);
        let epsilon = (a.epsilon_k * b.epsilon_k).sqrt();
        (sigma, epsilon)
    }
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_quotes = false;
    let mut escaped = false;
    for (i, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' && in_quotes {
            escaped = true;
            continue;
        }
        if ch == '"' {
            in_quotes = !in_quotes;
        } else if ch == '#' && !in_quotes {
            return &line[..i];
        }
    }
    line
}

fn parse_toml_string(raw: &str) -> Option<String> {
    let inner = raw.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                other => out.push(other),
            }
        } else {
            out.push(c);
        }
    }
    Some(out)
}

//! Frozen pre-run W7 reference liquid and sealed density band (`BD-120.01`; §17.3; §50.2).
//!
//! Enforces three pre-run invariants before `BD-120.02`'s harness may start a `G-RUNG-07` run:
//! 1. `probes/w7-md-pilot/w7-reference.toml` MUST exist and carry an MVC-0 item-1 pure n-alkane
//!    (`C14..=C25`), state point `(T, P)`, curated density, stated uncertainty, primary source
//!    citation, dev-only TraPPE parameter posture (`D-012`), and a declared band rule.
//! 2. The declared density band MUST be derived from the reference's stated uncertainty and NEVER
//!    wider than `10 %` of the reference density (`KILL-B5-03`; `DR-X2-05`; §17.3).
//! 3. The file's current BLAKE3 digest MUST match `probes/w7-md-pilot/w7-reference.seal` recorded
//!    before any run starts (`BD-142` ledger ingestion marker; §50.0, `D1P-025`). Any edit or band
//!    widening after sealing is refused and prints both the sealed and current digests.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use crate::b3;

/// Expected schema header for `w7-reference.toml`.
pub const W7_REFERENCE_SCHEMA: &str = "fchem.w7-reference.v1";

/// Expected schema header for `w7-reference.seal`.
pub const W7_REFERENCE_SEAL_SCHEMA: &str = "fchem.w7-reference-seal.v1";

/// Maximum permitted relative half-width of the declared density band (`KILL-B5-03`, `DR-X2-05`).
pub const MAX_BAND_RELATIVE_FRACTION: f64 = 0.10;

/// Default band derivation rule (`BD-120.01` step 3 `[U]`): stated uncertainty interval capped at ±10 %.
pub const DEFAULT_BAND_RULE: &str = "stated_uncertainty_capped_at_10pct";

/// Parsed and validated pre-run reference liquid declaration from `w7-reference.toml`.
#[derive(Clone, Debug, PartialEq)]
pub struct W7Reference {
    pub schema: String,
    pub bead: String,
    pub mvc_tier: String,
    pub mvc_item: String,
    pub substance_name: String,
    pub formula: String,
    pub cas: String,
    pub carbon_number: usize,
    pub ua_sites_per_chain: usize,
    pub pilot_chains: usize,
    pub pilot_total_sites: usize,
    pub temperature_k: f64,
    pub pressure_pa: f64,
    pub phase: String,
    pub density_kg_m3: f64,
    pub stated_uncertainty_kg_m3: f64,
    pub source_citation: String,
    pub source_doi: String,
    pub band_rule: String,
    pub band_max_relative_half_width: f64,
    pub band_half_width_kg_m3: f64,
    pub band_lower_kg_m3: f64,
    pub band_upper_kg_m3: f64,
    pub parameter_source: String,
    pub parameter_set: String,
    pub parameter_dev_only: bool,
    pub parameter_shippable: bool,
    pub tail_convention: String,
    pub receipt_label: String,
    pub ledger_ingestion: String,
    /// Canonical `b3:<64hex>` digest of the raw `w7-reference.toml` file bytes.
    pub source_blake3: String,
}

/// Pre-run seal record written in `w7-reference.seal`.
#[derive(Clone, Debug, PartialEq)]
pub struct W7ReferenceSeal {
    pub schema: String,
    pub bead: String,
    pub reference_file: String,
    pub reference_blake3: String,
    pub density_kg_m3: f64,
    pub band_half_width_kg_m3: f64,
    pub band_lower_kg_m3: f64,
    pub band_upper_kg_m3: f64,
    pub sealed_before_run: bool,
    pub ledger_ingestion: String,
    /// Canonical `b3:<64hex>` digest of the raw `w7-reference.seal` file bytes.
    pub seal_blake3: String,
}

/// Failure modes and refusals when loading or verifying `w7-reference.toml` and its seal.
#[derive(Clone, Debug, PartialEq)]
pub enum ReferenceError {
    /// `w7-reference.toml` is absent before the run.
    ReferenceAbsent { path: String },
    /// `w7-reference.seal` is absent before the run.
    SealAbsent { path: String },
    /// File could not be read or parsed as key/value TOML.
    Parse(String),
    /// Declared band half-width exceeds `10 %` of the reference density (`KILL-B5-03`; `DR-X2-05`).
    BandExceedsTenPercentCap {
        density_kg_m3: f64,
        half_width_kg_m3: f64,
        max_allowed_kg_m3: f64,
    },
    /// Declared band does not match the stated uncertainty rule or `[density - hw, density + hw]`.
    BandRuleViolation { reason: String },
    /// `w7-reference.toml` was edited after sealing (digest mismatch).
    SealDigestMismatch {
        path: String,
        sealed_digest: String,
        current_digest: String,
        sealed_band: (f64, f64),
        current_band: (f64, f64),
    },
    /// Semantic validation error (missing citation, non-alkane, shipped TraPPE, etc.).
    InvalidDeclaration(String),
}

impl fmt::Display for ReferenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReferenceAbsent { path } => {
                write!(f, "refused: pre-run reference file absent at `{path}` (BD-120.01)")
            }
            Self::SealAbsent { path } => {
                write!(f, "refused: pre-run reference seal absent at `{path}` (BD-120.01)")
            }
            Self::Parse(msg) => write!(f, "refused: malformed reference/seal TOML: {msg}"),
            Self::BandExceedsTenPercentCap {
                density_kg_m3,
                half_width_kg_m3,
                max_allowed_kg_m3,
            } => write!(
                f,
                "refused: declared density band half-width {half_width_kg_m3:.6} kg/m^3 exceeds 10% cap {max_allowed_kg_m3:.6} kg/m^3 for reference density {density_kg_m3:.6} kg/m^3 (KILL-B5-03 / DR-X2-05)"
            ),
            Self::BandRuleViolation { reason } => {
                write!(f, "refused: density band violates declared rule: {reason}")
            }
            Self::SealDigestMismatch {
                path,
                sealed_digest,
                current_digest,
                sealed_band,
                current_band,
            } => write!(
                f,
                "refused: `{path}` modified after seal (sealed_digest={sealed_digest}, current_digest={current_digest}, sealed_band=[{:.6}, {:.6}], current_band=[{:.6}, {:.6}])",
                sealed_band.0, sealed_band.1, current_band.0, current_band.1
            ),
            Self::InvalidDeclaration(msg) => {
                write!(f, "refused: invalid W7 reference declaration: {msg}")
            }
        }
    }
}

impl std::error::Error for ReferenceError {}

fn parse_flat_toml(text: &str) -> Result<BTreeMap<String, String>, ReferenceError> {
    let mut section = String::new();
    let mut map = BTreeMap::new();
    for (idx, raw_line) in text.lines().enumerate() {
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix('[') {
            let Some(name) = rest.strip_suffix(']') else {
                return Err(ReferenceError::Parse(format!(
                    "line {}: unclosed section header `{line}`",
                    idx + 1
                )));
            };
            section = name.trim().to_owned();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(ReferenceError::Parse(format!(
                "line {}: expected `key = value`, got `{line}`",
                idx + 1
            )));
        };
        let key = if section.is_empty() {
            k.trim().to_owned()
        } else {
            format!("{section}.{}", k.trim())
        };
        let val = v.trim().to_owned();
        if map.insert(key.clone(), val).is_some() {
            return Err(ReferenceError::Parse(format!(
                "line {}: duplicate key `{key}`",
                idx + 1
            )));
        }
    }
    Ok(map)
}

fn strip_comment(line: &str) -> &str {
    let mut in_quotes = false;
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_quotes => escaped = true,
            '"' => in_quotes = !in_quotes,
            '#' if !in_quotes => return &line[..idx],
            _ => {}
        }
    }
    line
}

fn req_str(map: &BTreeMap<String, String>, key: &str) -> Result<String, ReferenceError> {
    let raw = map
        .get(key)
        .ok_or_else(|| ReferenceError::Parse(format!("missing required key `{key}`")))?;
    let Some(inner) = raw.strip_prefix('"').and_then(|s| s.strip_suffix('"')) else {
        return Err(ReferenceError::Parse(format!(
            "key `{key}` must be a double-quoted string, got `{raw}`"
        )));
    };
    if inner.trim().is_empty() {
        return Err(ReferenceError::InvalidDeclaration(format!(
            "key `{key}` must be non-empty"
        )));
    }
    Ok(inner.to_owned())
}

fn req_f64(map: &BTreeMap<String, String>, key: &str) -> Result<f64, ReferenceError> {
    let raw = map
        .get(key)
        .ok_or_else(|| ReferenceError::Parse(format!("missing required key `{key}`")))?;
    let val: f64 = raw
        .parse()
        .map_err(|_| ReferenceError::Parse(format!("key `{key}` is not f64: `{raw}`")))?;
    if !val.is_finite() {
        return Err(ReferenceError::InvalidDeclaration(format!(
            "key `{key}` must be finite, got `{raw}`"
        )));
    }
    Ok(val)
}

fn req_usize(map: &BTreeMap<String, String>, key: &str) -> Result<usize, ReferenceError> {
    let raw = map
        .get(key)
        .ok_or_else(|| ReferenceError::Parse(format!("missing required key `{key}`")))?;
    raw.parse::<usize>()
        .map_err(|_| ReferenceError::Parse(format!("key `{key}` is not usize: `{raw}`")))
}

fn req_bool(map: &BTreeMap<String, String>, key: &str) -> Result<bool, ReferenceError> {
    let raw = map
        .get(key)
        .ok_or_else(|| ReferenceError::Parse(format!("missing required key `{key}`")))?;
    match raw.as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(ReferenceError::Parse(format!(
            "key `{key}` is not bool: `{raw}`"
        ))),
    }
}

fn is_valid_b3(s: &str) -> bool {
    s.strip_prefix("b3:").is_some_and(|hex| {
        hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

impl W7Reference {
    /// Parse and validate a `w7-reference.toml` payload from raw bytes.
    pub fn parse_bytes(bytes: &[u8]) -> Result<Self, ReferenceError> {
        let text = std::str::from_utf8(bytes)
            .map_err(|e| ReferenceError::Parse(format!("invalid UTF-8: {e}")))?;
        let map = parse_flat_toml(text)?;
        let source_blake3 = b3::digest(bytes);

        let schema = req_str(&map, "meta.schema")?;
        if schema != W7_REFERENCE_SCHEMA {
            return Err(ReferenceError::InvalidDeclaration(format!(
                "expected meta.schema=`{W7_REFERENCE_SCHEMA}`, got `{schema}`"
            )));
        }
        let bead = req_str(&map, "meta.bead")?;
        let mvc_tier = req_str(&map, "meta.mvc_tier")?;
        let mvc_item = req_str(&map, "meta.mvc_item")?;
        let receipt_label = req_str(&map, "meta.receipt_label")?;
        let ledger_ingestion = req_str(&map, "meta.ledger_ingestion")?;
        if receipt_label != "verification only" {
            return Err(ReferenceError::InvalidDeclaration(format!(
                "w7-md-pilot receipt_label must be `verification only`, got `{receipt_label}`"
            )));
        }

        let substance_name = req_str(&map, "substance.name")?;
        let formula = req_str(&map, "substance.formula")?;
        let cas = req_str(&map, "substance.cas")?;
        let carbon_number = req_usize(&map, "substance.carbon_number")?;
        if !(14..=25).contains(&carbon_number) {
            return Err(ReferenceError::InvalidDeclaration(format!(
                "MVC-0 item-1 n-alkanes cover C14..=C25 (§34.3), got carbon_number={carbon_number}"
            )));
        }
        let ua_sites_per_chain = req_usize(&map, "substance.ua_sites_per_chain")?;
        if ua_sites_per_chain != carbon_number {
            return Err(ReferenceError::InvalidDeclaration(format!(
                "united-atom linear n-alkane sites_per_chain ({ua_sites_per_chain}) must equal carbon_number ({carbon_number})"
            )));
        }
        let pilot_chains = req_usize(&map, "substance.pilot_chains")?;
        let pilot_total_sites = req_usize(&map, "substance.pilot_total_sites")?;
        if pilot_chains == 0 || pilot_chains * ua_sites_per_chain != pilot_total_sites {
            return Err(ReferenceError::InvalidDeclaration(format!(
                "pilot_chains ({pilot_chains}) * ua_sites_per_chain ({ua_sites_per_chain}) != pilot_total_sites ({pilot_total_sites})"
            )));
        }

        let temperature_k = req_f64(&map, "state_point.temperature_k")?;
        let pressure_pa = req_f64(&map, "state_point.pressure_pa")?;
        let phase = req_str(&map, "state_point.phase")?;
        if temperature_k <= 0.0 || pressure_pa <= 0.0 || phase != "liquid" {
            return Err(ReferenceError::InvalidDeclaration(format!(
                "state point must be a positive-T, positive-P liquid; got T={temperature_k}, P={pressure_pa}, phase=`{phase}`"
            )));
        }

        let density_kg_m3 = req_f64(&map, "reference_density.density_kg_m3")?;
        let stated_uncertainty_kg_m3 = req_f64(&map, "reference_density.stated_uncertainty_kg_m3")?;
        if density_kg_m3 <= 0.0 {
            return Err(ReferenceError::InvalidDeclaration(format!(
                "reference density must be > 0, got {density_kg_m3}"
            )));
        }
        if stated_uncertainty_kg_m3 <= 0.0 {
            return Err(ReferenceError::InvalidDeclaration(format!(
                "stated measurement uncertainty must be > 0, got {stated_uncertainty_kg_m3}"
            )));
        }
        let source_citation = req_str(&map, "reference_density.source_citation")?;
        let source_doi = req_str(&map, "reference_density.source_doi")?;

        let band_rule = req_str(&map, "band.rule")?;
        let band_max_relative_half_width = req_f64(&map, "band.max_relative_half_width")?;
        let band_half_width_kg_m3 = req_f64(&map, "band.half_width_kg_m3")?;
        let band_lower_kg_m3 = req_f64(&map, "band.lower_kg_m3")?;
        let band_upper_kg_m3 = req_f64(&map, "band.upper_kg_m3")?;

        // Enforce KILL-B5-03 / DR-X2-05 hard 10% cap at declaration time.
        let max_allowed = MAX_BAND_RELATIVE_FRACTION * density_kg_m3;
        if band_max_relative_half_width <= 0.0
            || band_max_relative_half_width > MAX_BAND_RELATIVE_FRACTION + 1e-12
        {
            return Err(ReferenceError::BandExceedsTenPercentCap {
                density_kg_m3,
                half_width_kg_m3: band_max_relative_half_width * density_kg_m3,
                max_allowed_kg_m3: max_allowed,
            });
        }
        if band_half_width_kg_m3 <= 0.0 {
            return Err(ReferenceError::BandRuleViolation {
                reason: format!("band.half_width_kg_m3 must be > 0, got {band_half_width_kg_m3}"),
            });
        }
        if band_half_width_kg_m3 > max_allowed + 1e-12 {
            return Err(ReferenceError::BandExceedsTenPercentCap {
                density_kg_m3,
                half_width_kg_m3: band_half_width_kg_m3,
                max_allowed_kg_m3: max_allowed,
            });
        }
        if band_rule == DEFAULT_BAND_RULE {
            let expected_hw = stated_uncertainty_kg_m3.min(max_allowed);
            if (band_half_width_kg_m3 - expected_hw).abs() > 1e-9 {
                return Err(ReferenceError::BandRuleViolation {
                    reason: format!(
                        "band.half_width_kg_m3 ({band_half_width_kg_m3:.6}) does not match {DEFAULT_BAND_RULE} expected min(stated_uncertainty={stated_uncertainty_kg_m3:.6}, 10% cap={max_allowed:.6}) = {expected_hw:.6}"
                    ),
                });
            }
        } else {
            return Err(ReferenceError::BandRuleViolation {
                reason: format!(
                    "unsupported band.rule `{band_rule}`; expected `{DEFAULT_BAND_RULE}`"
                ),
            });
        }
        let expected_lo = density_kg_m3 - band_half_width_kg_m3;
        let expected_hi = density_kg_m3 + band_half_width_kg_m3;
        if (band_lower_kg_m3 - expected_lo).abs() > 1e-6
            || (band_upper_kg_m3 - expected_hi).abs() > 1e-6
        {
            return Err(ReferenceError::BandRuleViolation {
                reason: format!(
                    "declared [lower, upper] = [{band_lower_kg_m3:.6}, {band_upper_kg_m3:.6}] disagrees with density ± half_width = [{expected_lo:.6}, {expected_hi:.6}]"
                ),
            });
        }

        let parameter_source = req_str(&map, "parameters.parameter_source")?;
        let parameter_set = req_str(&map, "parameters.parameter_set")?;
        let parameter_dev_only = req_bool(&map, "parameters.dev_only")?;
        let parameter_shippable = req_bool(&map, "parameters.shippable")?;
        let tail_convention = req_str(&map, "parameters.tail_convention")?;
        if !parameter_dev_only || parameter_shippable {
            return Err(ReferenceError::InvalidDeclaration(
                "TraPPE-UA parameters in w7-md-pilot must stay dev_only=true, shippable=false (D-012; INV-RUNG-15)"
                    .to_owned(),
            ));
        }

        Ok(Self {
            schema,
            bead,
            mvc_tier,
            mvc_item,
            substance_name,
            formula,
            cas,
            carbon_number,
            ua_sites_per_chain,
            pilot_chains,
            pilot_total_sites,
            temperature_k,
            pressure_pa,
            phase,
            density_kg_m3,
            stated_uncertainty_kg_m3,
            source_citation,
            source_doi,
            band_rule,
            band_max_relative_half_width,
            band_half_width_kg_m3,
            band_lower_kg_m3,
            band_upper_kg_m3,
            parameter_source,
            parameter_set,
            parameter_dev_only,
            parameter_shippable,
            tail_convention,
            receipt_label,
            ledger_ingestion,
            source_blake3,
        })
    }

    /// Load and validate `w7-reference.toml` from `path`. Refuses with `ReferenceAbsent` if missing.
    pub fn load_from_file(path: &Path) -> Result<Self, ReferenceError> {
        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(ReferenceError::ReferenceAbsent {
                    path: path.display().to_string(),
                });
            }
            Err(e) => {
                return Err(ReferenceError::Parse(format!(
                    "failed reading `{}`: {e}",
                    path.display()
                )));
            }
        };
        Self::parse_bytes(&bytes)
    }

    /// Check whether an observed density (kg/m^3) lies inside the closed sealed band.
    #[must_use]
    pub fn density_within_band(&self, observed_kg_m3: f64) -> bool {
        observed_kg_m3.is_finite()
            && observed_kg_m3 >= self.band_lower_kg_m3
            && observed_kg_m3 <= self.band_upper_kg_m3
    }
}

impl W7ReferenceSeal {
    /// Parse and validate a `w7-reference.seal` payload from raw bytes.
    pub fn parse_bytes(bytes: &[u8]) -> Result<Self, ReferenceError> {
        let text = std::str::from_utf8(bytes)
            .map_err(|e| ReferenceError::Parse(format!("seal invalid UTF-8: {e}")))?;
        let map = parse_flat_toml(text)?;
        let seal_blake3 = b3::digest(bytes);

        let schema = req_str(&map, "seal.schema")?;
        if schema != W7_REFERENCE_SEAL_SCHEMA {
            return Err(ReferenceError::InvalidDeclaration(format!(
                "expected seal.schema=`{W7_REFERENCE_SEAL_SCHEMA}`, got `{schema}`"
            )));
        }
        let bead = req_str(&map, "seal.bead")?;
        let reference_file = req_str(&map, "seal.reference_file")?;
        let reference_blake3 = req_str(&map, "seal.reference_blake3")?;
        if !is_valid_b3(&reference_blake3) {
            return Err(ReferenceError::Parse(format!(
                "seal.reference_blake3 must be `b3:<64-lower-hex>`, got `{reference_blake3}`"
            )));
        }
        let density_kg_m3 = req_f64(&map, "seal.density_kg_m3")?;
        let band_half_width_kg_m3 = req_f64(&map, "seal.band_half_width_kg_m3")?;
        let band_lower_kg_m3 = req_f64(&map, "seal.band_lower_kg_m3")?;
        let band_upper_kg_m3 = req_f64(&map, "seal.band_upper_kg_m3")?;
        let sealed_before_run = req_bool(&map, "seal.sealed_before_run")?;
        let ledger_ingestion = req_str(&map, "seal.ledger_ingestion")?;
        if !sealed_before_run {
            return Err(ReferenceError::InvalidDeclaration(
                "seal.sealed_before_run must be true (BD-120.01)".to_owned(),
            ));
        }

        Ok(Self {
            schema,
            bead,
            reference_file,
            reference_blake3,
            density_kg_m3,
            band_half_width_kg_m3,
            band_lower_kg_m3,
            band_upper_kg_m3,
            sealed_before_run,
            ledger_ingestion,
            seal_blake3,
        })
    }

    /// Load and validate `w7-reference.seal` from `path`. Refuses with `SealAbsent` if missing.
    pub fn load_from_file(path: &Path) -> Result<Self, ReferenceError> {
        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(ReferenceError::SealAbsent {
                    path: path.display().to_string(),
                });
            }
            Err(e) => {
                return Err(ReferenceError::Parse(format!(
                    "failed reading seal `{}`: {e}",
                    path.display()
                )));
            }
        };
        Self::parse_bytes(&bytes)
    }
}

/// Verify that `ref_path` (`w7-reference.toml`) exists, passes declaration & ≤10% band checks,
/// and matches `seal_path` (`w7-reference.seal`) byte-for-byte via BLAKE3.
pub fn verify_sealed_reference(
    ref_path: &Path,
    seal_path: &Path,
) -> Result<(W7Reference, W7ReferenceSeal), ReferenceError> {
    let seal = W7ReferenceSeal::load_from_file(seal_path)?;
    let raw_ref = match std::fs::read(ref_path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(ReferenceError::ReferenceAbsent {
                path: ref_path.display().to_string(),
            });
        }
        Err(e) => {
            return Err(ReferenceError::Parse(format!(
                "failed reading `{}`: {e}",
                ref_path.display()
            )));
        }
    };
    let current_digest = b3::digest(&raw_ref);
    let parsed_ref = W7Reference::parse_bytes(&raw_ref);
    if current_digest != seal.reference_blake3 {
        let current_band = match &parsed_ref {
            Ok(r) => (r.band_lower_kg_m3, r.band_upper_kg_m3),
            Err(_) => (f64::NAN, f64::NAN),
        };
        return Err(ReferenceError::SealDigestMismatch {
            path: ref_path.display().to_string(),
            sealed_digest: seal.reference_blake3,
            current_digest,
            sealed_band: (seal.band_lower_kg_m3, seal.band_upper_kg_m3),
            current_band,
        });
    }
    let reference = parsed_ref?;
    if (reference.band_lower_kg_m3 - seal.band_lower_kg_m3).abs() > 1e-9
        || (reference.band_upper_kg_m3 - seal.band_upper_kg_m3).abs() > 1e-9
        || (reference.band_half_width_kg_m3 - seal.band_half_width_kg_m3).abs() > 1e-9
        || (reference.density_kg_m3 - seal.density_kg_m3).abs() > 1e-9
    {
        return Err(ReferenceError::SealDigestMismatch {
            path: ref_path.display().to_string(),
            sealed_digest: seal.reference_blake3,
            current_digest,
            sealed_band: (seal.band_lower_kg_m3, seal.band_upper_kg_m3),
            current_band: (reference.band_lower_kg_m3, reference.band_upper_kg_m3),
        });
    }
    Ok((reference, seal))
}

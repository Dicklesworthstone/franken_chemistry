//! Frozen M1 wedge acceptance manifest (`docs/delivery/wedge-1-manifest.json`) for `KILL-VV-01`
//! and `KILL-WEDGE-06` (`BD-063.08`; plan §37.5, §40.3, §51.1, §54.10).
//!
//! Freezes the M1 wedge claim-row keys at M0 exit so the month-6 ratio denominator (`>= 50%` of
//! frozen keys `green` with live batteries, exact integer `2 * green >= denominator`) cannot be
//! shrunk mid-phase by dropping inconvenient rows. Protected by CGR-07 (`registries/non_deletion.toml`,
//! `extractor = "json-keys"`, `rows = ["claim_keys"]`).
//!
//! Refuses an empty key set (`"a missing or empty denominator cannot qualify"`, §51.1), duplicate
//! keys, any key absent from `fchem-claims.json`, or a tampered `keys_blake3` digest.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::check_corpus_licenses::corpus::parse_b3;
use crate::journey::b3;
use crate::json::{JsonValue, format_json_string as jstr, parse_json_strict};
use crate::loc::records::UtcDate;

use super::model::{GateState, Registry};

/// Canonical schema tag for `docs/delivery/wedge-1-manifest.json`.
pub const WEDGE_MANIFEST_SCHEMA: &str = "fchem.wedge-manifest.v1";

/// Workspace-relative path of the frozen M1 wedge acceptance manifest.
pub const WEDGE_1_MANIFEST_PATH: &str = "docs/delivery/wedge-1-manifest.json";

/// Journey identifiers whose claim rows form the M1 wedge (`G-WEDGE-01` / `KILL-VV-01`) denominator.
pub const WEDGE_1_JOURNEYS: &[&str] = &["J0-network", "J0-touch", "J-A-01", "J-B-01", "J-B-02"];

const SELECTION_RULE: &str =
    "fchem-claims.json rows whose journeys name an M1 wedge journey (J0-network, J0-touch, J-A-01, J-B-01, J-B-02)";

const KILL_VV_01_REENTRY: &str = "Freeze new crates, new rows and all [F]/[M] lanes; work only wedge rows until >= 50% of frozen keys in docs/delivery/wedge-1-manifest.json are green (§40.3, §51.1, §54.10)";

/// Parsed frozen wedge manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrozenWedgeManifest {
    pub schema: String,
    pub frozen_on: String,
    pub denominator: usize,
    pub claims_blake3: String,
    pub keys_blake3: String,
    pub claim_keys: Vec<String>,
}

/// §54.0 rule 7 three-field `KILL-VV-01` status over a frozen wedge manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KillVv01Status {
    pub kill_id: &'static str,
    pub fired: bool,
    pub green_count: usize,
    pub denominator: usize,
    pub test_disposition: &'static str,
    pub scientific_conclusion: &'static str,
    pub portfolio_action: &'static str,
    pub reentry_criterion: Option<&'static str>,
}

/// Live integrity and ratio tally against `fchem-claims.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WedgeManifestTally {
    pub manifest_blake3: String,
    pub keys_blake3: String,
    pub frozen_on: String,
    pub green_keys: Vec<String>,
    pub non_green_keys: Vec<String>,
    pub kill_vv_01: KillVv01Status,
}

impl WedgeManifestTally {
    /// Human-readable one-line summary (never merges the three §54.0 rule 7 fields).
    #[must_use]
    pub fn summary_line(&self) -> String {
        let s = &self.kill_vv_01;
        format!(
            "wedge-1-manifest: green={}/{}, keys_blake3={}, manifest_blake3={}, KILL-VV-01(fired={}, test_disposition={}, scientific_conclusion={}, portfolio_action={})",
            s.green_count,
            s.denominator,
            self.keys_blake3,
            self.manifest_blake3,
            s.fired,
            s.test_disposition,
            s.scientific_conclusion,
            s.portfolio_action
        )
    }

    /// JSON representation for CLI `--json` consumers.
    #[must_use]
    pub fn render_json(&self) -> String {
        let s = &self.kill_vv_01;
        let reentry = match s.reentry_criterion {
            Some(r) => jstr(r),
            None => "null".to_owned(),
        };
        format!(
            "{{\"schema\":{},\"frozen_on\":{},\"manifest_blake3\":{},\"keys_blake3\":{},\"green_count\":{},\"denominator\":{},\"kill_vv_01\":{{\"kill_id\":{},\"fired\":{},\"test_disposition\":{},\"scientific_conclusion\":{},\"portfolio_action\":{},\"reentry_criterion\":{}}}}}",
            jstr(WEDGE_MANIFEST_SCHEMA),
            jstr(&self.frozen_on),
            jstr(&self.manifest_blake3),
            jstr(&self.keys_blake3),
            s.green_count,
            s.denominator,
            jstr(s.kill_id),
            s.fired,
            jstr(s.test_disposition),
            jstr(s.scientific_conclusion),
            jstr(s.portfolio_action),
            reentry,
        )
    }
}

/// Canonical BLAKE3 digest over the sorted unique claim-row keys (newline-terminated).
#[must_use]
pub fn keys_digest(sorted_unique_keys: &[String]) -> String {
    let mut buf = String::new();
    for k in sorted_unique_keys {
        buf.push_str(k);
        buf.push('\n');
    }
    b3::digest(buf.as_bytes())
}

/// Select the canonical sorted M1 wedge claim-row keys from `reg`.
#[must_use]
pub fn select_wedge_1_keys(reg: &Registry) -> Vec<String> {
    let mut keys = BTreeSet::new();
    for row in &reg.rows {
        if row
            .journeys
            .iter()
            .any(|j| WEDGE_1_JOURNEYS.contains(&j.as_str()))
        {
            keys.insert(row.key.to_string());
        }
    }
    keys.into_iter().collect()
}

/// Freeze `keys` against `reg`, returning `(canonical_json, manifest_blake3)`.
///
/// # Errors
/// Fails closed if `frozen_on` is not a valid ISO date (`YYYY-MM-DD`), if `keys` is empty
/// (§51.1: "a missing or empty denominator cannot qualify"), if `keys` contains duplicates, or
/// if any key is absent from `reg`.
pub fn freeze_manifest(
    reg: &Registry,
    claims_raw: &str,
    keys: &[String],
    frozen_on: &str,
) -> Result<(String, String), String> {
    UtcDate::parse(frozen_on)
        .map_err(|e| format!("wedge manifest `frozen_on` `{frozen_on}` invalid: {e}"))?;
    if keys.is_empty() {
        return Err(
            "refusing empty wedge-1-manifest key set: a missing or empty denominator cannot qualify (§51.1, KILL-VV-01)"
                .to_owned(),
        );
    }
    let present: BTreeSet<String> = reg.rows.iter().map(|r| r.key.to_string()).collect();
    let mut sorted = BTreeSet::new();
    for k in keys {
        if k.trim().is_empty() {
            return Err("refusing blank claim-row key in wedge-1-manifest".to_owned());
        }
        if !sorted.insert(k.clone()) {
            return Err(format!("refusing duplicate claim-row key `{k}` in wedge-1-manifest"));
        }
        if !present.contains(k) {
            return Err(format!(
                "refusing wedge-1-manifest key `{k}`: absent from fchem-claims.json"
            ));
        }
    }
    let ordered: Vec<String> = sorted.into_iter().collect();
    let k_dig = keys_digest(&ordered);
    let c_dig = b3::digest(claims_raw.as_bytes());

    let mut out = String::new();
    let _ = writeln!(out, "{{");
    let _ = writeln!(out, "  \"schema\": {},", jstr(WEDGE_MANIFEST_SCHEMA));
    let _ = writeln!(out, "  \"bead\": \"BD-063.08\",");
    let _ = writeln!(out, "  \"kill_id\": \"KILL-VV-01\",");
    let _ = writeln!(out, "  \"target_gate\": \"G-WEDGE-01\",");
    let _ = writeln!(out, "  \"frozen_on\": {},", jstr(frozen_on));
    let _ = writeln!(out, "  \"selection_rule\": {},", jstr(SELECTION_RULE));
    let _ = writeln!(out, "  \"denominator\": {},", ordered.len());
    let _ = writeln!(out, "  \"claims_blake3\": {},", jstr(&c_dig));
    let _ = writeln!(out, "  \"keys_blake3\": {},", jstr(&k_dig));
    let _ = writeln!(out, "  \"claim_keys\": {{");
    for (idx, k) in ordered.iter().enumerate() {
        let comma = if idx + 1 < ordered.len() { "," } else { "" };
        let _ = writeln!(out, "    {}: \"frozen\"{comma}", jstr(k));
    }
    let _ = writeln!(out, "  }}");
    let _ = writeln!(out, "}}");

    let m_dig = b3::digest(out.as_bytes());
    Ok((out, m_dig))
}

/// Strictly parse and self-verify a frozen `wedge-1-manifest.json` document.
///
/// # Errors
/// Fails closed on malformed JSON, duplicate object keys, missing/unknown fields, bad schema or
/// dates, empty `claim_keys`, denominator mismatch, or `keys_blake3` mismatch.
pub fn parse_manifest(raw: &str) -> Result<FrozenWedgeManifest, String> {
    let val = parse_json_strict(raw).map_err(|e| format!("wedge-1-manifest JSON invalid: {e}"))?;
    let obj = val
        .as_object()
        .ok_or("wedge-1-manifest root must be a JSON object")?;
    let allowed = [
        "schema",
        "bead",
        "kill_id",
        "target_gate",
        "frozen_on",
        "selection_rule",
        "denominator",
        "claims_blake3",
        "keys_blake3",
        "claim_keys",
    ];
    for k in obj.keys() {
        if !allowed.contains(&k.as_str()) {
            return Err(format!("wedge-1-manifest unknown field `{k}`"));
        }
    }
    let req_str = |k: &str| -> Result<&str, String> {
        obj.get(k)
            .and_then(JsonValue::as_str)
            .ok_or_else(|| format!("wedge-1-manifest missing or non-string `{k}`"))
    };
    let schema = req_str("schema")?;
    if schema != WEDGE_MANIFEST_SCHEMA {
        return Err(format!(
            "wedge-1-manifest expected schema `{WEDGE_MANIFEST_SCHEMA}`, got `{schema}`"
        ));
    }
    if req_str("bead")? != "BD-063.08" {
        return Err("wedge-1-manifest `bead` must be `BD-063.08`".to_owned());
    }
    if req_str("kill_id")? != "KILL-VV-01" {
        return Err("wedge-1-manifest `kill_id` must be `KILL-VV-01`".to_owned());
    }
    if req_str("target_gate")? != "G-WEDGE-01" {
        return Err("wedge-1-manifest `target_gate` must be `G-WEDGE-01`".to_owned());
    }
    let frozen_on = req_str("frozen_on")?;
    UtcDate::parse(frozen_on)
        .map_err(|e| format!("wedge-1-manifest invalid `frozen_on` `{frozen_on}`: {e}"))?;
    if req_str("selection_rule")?.trim().is_empty() {
        return Err("wedge-1-manifest `selection_rule` must be non-blank".to_owned());
    }
    let claims_blake3 = req_str("claims_blake3")?;
    if parse_b3(claims_blake3).is_none() {
        return Err(format!(
            "wedge-1-manifest invalid `claims_blake3` `{claims_blake3}`"
        ));
    }
    let keys_blake3 = req_str("keys_blake3")?;
    if parse_b3(keys_blake3).is_none() {
        return Err(format!(
            "wedge-1-manifest invalid `keys_blake3` `{keys_blake3}`"
        ));
    }
    let denom_u64 = obj
        .get("denominator")
        .and_then(JsonValue::as_u64)
        .ok_or("wedge-1-manifest `denominator` must be a non-negative integer")?;
    let denominator = usize::try_from(denom_u64)
        .map_err(|_| "wedge-1-manifest `denominator` exceeds platform usize".to_owned())?;
    let key_map = obj
        .get("claim_keys")
        .and_then(JsonValue::as_object)
        .ok_or("wedge-1-manifest `claim_keys` must be a JSON object")?;
    if key_map.is_empty() {
        return Err(
            "wedge-1-manifest `claim_keys` is empty: a missing or empty denominator cannot qualify (§51.1)"
                .to_owned(),
        );
    }
    let mut claim_keys = Vec::with_capacity(key_map.len());
    for (k, v) in key_map {
        let parts: Vec<&str> = k.split('/').collect();
        if parts.len() != 3 || !parts.into_iter().all(super::model::is_kebab) {
            return Err(format!(
                "wedge-1-manifest key `{k}` must be a canonical kebab-case `family/image/qoi` row key"
            ));
        }
        if v.as_str() != Some("frozen") {
            return Err(format!(
                "wedge-1-manifest key `{k}` must map to \"frozen\" (key-only manifest)"
            ));
        }
        claim_keys.push(k.clone());
    }
    if denominator != claim_keys.len() {
        return Err(format!(
            "wedge-1-manifest `denominator` ({denominator}) != claim_keys count ({})",
            claim_keys.len()
        ));
    }
    let computed_keys = keys_digest(&claim_keys);
    if keys_blake3 != computed_keys {
        return Err(format!(
            "wedge-1-manifest `keys_blake3` mismatch: declared `{keys_blake3}`, computed `{computed_keys}`"
        ));
    }
    Ok(FrozenWedgeManifest {
        schema: schema.to_owned(),
        frozen_on: frozen_on.to_owned(),
        denominator,
        claims_blake3: claims_blake3.to_owned(),
        keys_blake3: keys_blake3.to_owned(),
        claim_keys,
    })
}

/// Verify `raw` against `reg` and compute the exact-integer `KILL-VV-01` tally (`2 * green >= denom`).
///
/// # Errors
/// Fails closed if `raw` is malformed/tampered/empty or if any frozen key is absent from `reg`.
pub fn tally_manifest(reg: &Registry, raw: &str) -> Result<WedgeManifestTally, String> {
    let manifest = parse_manifest(raw)?;
    let by_key: BTreeMap<String, GateState> = reg
        .rows
        .iter()
        .map(|r| (r.key.to_string(), r.gate))
        .collect();
    let mut green_keys = Vec::new();
    let mut non_green_keys = Vec::new();
    for k in &manifest.claim_keys {
        let Some(&state) = by_key.get(k) else {
            return Err(format!(
                "frozen wedge-1-manifest key `{k}` is missing from fchem-claims.json"
            ));
        };
        if state == GateState::Green {
            green_keys.push(k.clone());
        } else {
            non_green_keys.push(k.clone());
        }
    }
    let green_count = green_keys.len();
    let denominator = manifest.denominator;
    let met = (green_count as u128) * 2 >= (denominator as u128);
    let kill_vv_01 = if met {
        KillVv01Status {
            kill_id: "KILL-VV-01",
            fired: false,
            green_count,
            denominator,
            test_disposition: "CriterionMet",
            scientific_conclusion: "Inconclusive",
            portfolio_action: "Continue",
            reentry_criterion: None,
        }
    } else {
        KillVv01Status {
            kill_id: "KILL-VV-01",
            fired: true,
            green_count,
            denominator,
            test_disposition: "CriterionNotMet",
            scientific_conclusion: "Inconclusive",
            portfolio_action: "Shelve",
            reentry_criterion: Some(KILL_VV_01_REENTRY),
        }
    };
    Ok(WedgeManifestTally {
        manifest_blake3: b3::digest(raw.as_bytes()),
        keys_blake3: manifest.keys_blake3,
        frozen_on: manifest.frozen_on,
        green_keys,
        non_green_keys,
        kill_vv_01,
    })
}

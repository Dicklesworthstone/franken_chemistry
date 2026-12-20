//! Endpoint mandatory-axes lint driven from the key registry file (plan §8.7, §30.4, §30.5; G-DATA-13; BD-126.02).
//!
//! Reads the mandatory-axis table from the key registry TOML file (default `registries/property_keys.toml`), never
//! from code constants: editing the registry file changes the verdict with no code change. Refuses missing axes with
//! `FCHEM-DATA-AXES-MISSING` naming the axis; `*_known [0,0]` satisfies a known-axis (INV-ID-03; OPEN-ID-02 `basis`)
//! except axes marked `no_unknown_axes` (OPEN-ID-01 `heating_rate`). Never emits `FCHEM-ID-MISSING-AXIS` or
//! `FCHEM-ID-REFERENCE-SCOPE`.

use crate::lint::durability_axes::{
    AxisValue, axes_refusal, axis_satisfied, parse_card_fields, reject_state_in_key,
};
use crate::refusal::{Refusal, Result, Rule};
use std::collections::BTreeMap;
use std::path::Path;

/// Default workspace-relative path of the §30.5 property-key mandatory-axis registry.
pub const DEFAULT_KEY_REGISTRY_PATH: &str = "registries/property_keys.toml";

/// One registered §30.5 key entry loaded from the key registry data file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyAxisSpec {
    pub name: String,
    pub family: String,
    pub aliases: Vec<String>,
    pub mandatory_axes: Vec<String>,
    pub no_unknown_axes: Vec<String>,
    pub when_film_axes: Vec<String>,
    pub when_compression_axes: Vec<String>,
    pub any_of_axes: Vec<Vec<String>>,
}

/// Key registry loaded from data at lint time (zero hardcoded key-axis constants).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyAxisRegistry {
    pub schema_version: String,
    pub forbidden_prefixes: Vec<String>,
    pub state_axes: Vec<String>,
    entries: BTreeMap<String, KeyAxisSpec>,
    aliases: BTreeMap<String, String>,
}

impl KeyAxisRegistry {
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path).map_err(|e| Refusal::io("read key registry", &e))?;
        Self::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Self> {
        let mut reg = Self {
            schema_version: String::new(),
            forbidden_prefixes: Vec::new(),
            state_axes: Vec::new(),
            entries: BTreeMap::new(),
            aliases: BTreeMap::new(),
        };
        let mut cur: Option<KeyAxisSpec> = None;
        for (i, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            if line == "[[key]]" {
                if let Some(entry) = cur.take() {
                    reg.insert(entry)?;
                }
                cur = Some(KeyAxisSpec {
                    name: String::new(),
                    family: String::new(),
                    aliases: Vec::new(),
                    mandatory_axes: Vec::new(),
                    no_unknown_axes: Vec::new(),
                    when_film_axes: Vec::new(),
                    when_compression_axes: Vec::new(),
                    any_of_axes: Vec::new(),
                });
                continue;
            }
            let (k, v) = line.split_once('=').ok_or_else(|| {
                Refusal::new(Rule::CorpusLayout, format!("key registry line {}: expected `k = v`", i + 1), "fix registries/property_keys.toml")
            })?;
            let (k, v) = (k.trim(), v.trim());
            match cur.as_mut() {
                None => match k {
                    "schema_version" => reg.schema_version = parse_str(v)?,
                    "forbidden_prefixes" => reg.forbidden_prefixes = parse_str_list(v)?,
                    "state_axes" => reg.state_axes = parse_str_list(v)?,
                    _ => {}
                },
                Some(entry) => match k {
                    "name" => entry.name = parse_str(v)?,
                    "family" => entry.family = parse_str(v)?,
                    "aliases" => entry.aliases = parse_str_list(v)?,
                    "mandatory_axes" => entry.mandatory_axes = parse_str_list(v)?,
                    "no_unknown_axes" => entry.no_unknown_axes = parse_str_list(v)?,
                    "when_film_axes" => entry.when_film_axes = parse_str_list(v)?,
                    "when_compression_axes" => entry.when_compression_axes = parse_str_list(v)?,
                    "any_of_axes" => {
                        entry.any_of_axes = parse_str_list(v)?
                            .into_iter()
                            .map(|g| g.split('|').map(str::to_owned).collect())
                            .collect();
                    }
                    _ => {}
                },
            }
        }
        if let Some(entry) = cur.take() {
            reg.insert(entry)?;
        }
        if reg.schema_version != "fchem.property-keys.v1" || reg.entries.is_empty() {
            return Err(Refusal::new(
                Rule::CorpusLayout,
                "key registry missing schema_version `fchem.property-keys.v1` or keys",
                "supply a valid §30.5 key registry file",
            ));
        }
        Ok(reg)
    }

    fn insert(&mut self, entry: KeyAxisSpec) -> Result<()> {
        if entry.name.is_empty() {
            return Err(Refusal::new(Rule::CorpusLayout, "key registry entry missing `name`", "name every [[key]]"));
        }
        for alias in &entry.aliases {
            self.aliases.insert(alias.clone(), entry.name.clone());
        }
        self.entries.insert(entry.name.clone(), entry);
        Ok(())
    }

    pub fn get(&self, key: &str) -> Option<&KeyAxisSpec> {
        self.entries
            .get(key)
            .or_else(|| self.aliases.get(key).and_then(|k| self.entries.get(k)))
    }

    pub fn entries(&self) -> impl Iterator<Item = &KeyAxisSpec> {
        self.entries.values()
    }

    /// Lint an endpoint card against this loaded key registry (G-DATA-13).
    pub fn lint_card(&self, card: &EndpointCard) -> Result<()> {
        for prefix in &self.forbidden_prefixes {
            if card.property_key.starts_with(prefix) {
                return Err(axes_refusal(format!(
                    "card `{}` uses forbidden key `{}` (DR-X1-9)",
                    card.card_id, card.property_key
                )));
            }
        }
        let Some(spec) = self.get(&card.property_key) else {
            let states: Vec<&str> = self.state_axes.iter().map(String::as_str).collect();
            reject_state_in_key(&card.property_key, &states)?;
            return Ok(());
        };
        let mut required: Vec<&str> = spec.mandatory_axes.iter().map(String::as_str).collect();
        if matches!(card.axes.get("specimen_form"), Some(AxisValue::Declared(s)) if s == "film") {
            required.extend(spec.when_film_axes.iter().map(String::as_str));
        }
        if matches!(card.axes.get("deformation_mode"), Some(AxisValue::Declared(s)) if s == "compression")
            || matches!(card.axes.get("specimen_form"), Some(AxisValue::Declared(s)) if s == "foam")
        {
            required.extend(spec.when_compression_axes.iter().map(String::as_str));
        }
        for axis in required {
            let forbid_unknown = spec.no_unknown_axes.iter().any(|a| a == axis);
            let ok = axis_satisfied(&card.axes, axis, forbid_unknown)
                && (!forbid_unknown
                    || !matches!(card.axes.get(axis), Some(AxisValue::Numeric { lo, .. }) if *lo <= 0.0));
            if !ok {
                return Err(axes_refusal(format!(
                    "endpoint card `{}` (key `{}`, family `{}`) is missing mandatory §30.5 axis `{axis}`",
                    card.card_id, spec.name, spec.family
                )));
            }
        }
        for group in &spec.any_of_axes {
            if !group.iter().any(|ax| axis_satisfied(&card.axes, ax, false)) {
                let joined = group.join("|");
                return Err(axes_refusal(format!(
                    "endpoint card `{}` (key `{}`, family `{}`) is missing mandatory §30.5 axis `{joined}`",
                    card.card_id, spec.name, spec.family
                )));
            }
        }
        Ok(())
    }

    pub fn lint_text(&self, text: &str) -> Result<()> {
        self.lint_card(&EndpointCard::parse(text)?)
    }
}

/// An endpoint card carrying a §30.5 property key and its declared axes.
#[derive(Clone, Debug, PartialEq)]
pub struct EndpointCard {
    pub card_id: String,
    pub property_key: String,
    pub axes: BTreeMap<String, AxisValue>,
}

impl EndpointCard {
    pub fn parse(text: &str) -> Result<Self> {
        let mut fields = parse_card_fields(text)?;
        let card_id = match fields.remove("card_id").or_else(|| fields.remove("id")) {
            Some(AxisValue::Declared(s)) => s,
            _ => "unnamed-endpoint-card".to_owned(),
        };
        let property_key = match fields.remove("property").or_else(|| fields.remove("key")) {
            Some(AxisValue::Declared(s)) => s,
            _ => return Err(axes_refusal("endpoint card omits `property` key")),
        };
        Ok(Self { card_id, property_key, axes: fields })
    }
}

fn parse_str(raw: &str) -> Result<String> {
    raw.strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .map(str::to_owned)
        .ok_or_else(|| Refusal::new(Rule::CorpusLayout, format!("expected quoted string, got {raw:?}"), "quote strings in property_keys.toml"))
}

fn parse_str_list(raw: &str) -> Result<Vec<String>> {
    let inner = raw
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(|| Refusal::new(Rule::CorpusLayout, format!("expected list, got {raw:?}"), "use TOML string arrays"))?
        .trim();
    if inner.is_empty() {
        return Ok(Vec::new());
    }
    inner.split(',').map(|item| parse_str(item.trim())).collect()
}

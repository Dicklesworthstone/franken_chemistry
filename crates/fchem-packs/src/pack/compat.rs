//! Schema compatibility matrix loader and lossless/lossy payload migrations (`BD-556.04`;
//! plan §32.11; `registries/pack-compat.toml`; `G-DATA-92`).

use crate::pack::composite::{DroppedExtension, LossReport};
use crate::pack::{PackId, b3};
use crate::refusal::{Refusal, Result, Rule};
use std::path::Path;

/// Relative path of the committed compatibility matrix registry.
pub const PACK_COMPAT_FILE: &str = "registries/pack-compat.toml";

/// Whether a registered migration pair is lossless (bidirectional round-trip) or lossy (one-way).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MigrationMode {
    Lossless,
    Lossy,
}

/// One declared migration entry in `registries/pack-compat.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MigrationEntry {
    pub extension: String,
    pub from_schema: String,
    pub to_schema: String,
    pub mode: MigrationMode,
    pub bidirectional: bool,
    pub dropped_fields: Vec<String>,
    pub withdrawn_permissions: Vec<String>,
    pub retained_summary: String,
}

/// Outcome of migrating one extension payload between two schemas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MigrationOutcome {
    /// Lossless migration (round-trips byte-identically under the reverse migration).
    Lossless { bytes: Vec<u8> },
    /// One-way lossy migration accompanied by its explicit [`LossReport`].
    Lossy {
        bytes: Vec<u8>,
        loss_report: LossReport,
    },
}

impl MigrationOutcome {
    pub fn bytes(&self) -> &[u8] {
        match self {
            Self::Lossless { bytes } | Self::Lossy { bytes, .. } => bytes,
        }
    }

    pub fn loss_report(&self) -> Option<&LossReport> {
        match self {
            Self::Lossless { .. } => None,
            Self::Lossy { loss_report, .. } => Some(loss_report),
        }
    }
}

/// Parsed `registries/pack-compat.toml` compatibility matrix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompatMatrix {
    pub schema: String,
    pub entries: Vec<MigrationEntry>,
    pub digest: [u8; 32],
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

fn parse_quoted(raw: &str) -> Result<String> {
    let Some(inner) = raw.strip_prefix('"').and_then(|s| s.strip_suffix('"')) else {
        return Err(Refusal::new(
            Rule::EmitGrammar,
            format!("pack-compat.toml: expected quoted string, got {raw:?}"),
            "keep registries/pack-compat.toml in canonical TOML format",
        ));
    };
    Ok(inner.replace("\\\"", "\"").replace("\\\\", "\\"))
}

fn parse_str_array(raw: &str) -> Result<Vec<String>> {
    let Some(inner) = raw.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else {
        return Err(Refusal::new(
            Rule::EmitGrammar,
            format!("pack-compat.toml: expected array, got {raw:?}"),
            "encode string lists as [...] in registries/pack-compat.toml",
        ));
    };
    let inner = inner.trim();
    if inner.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for item in inner.split(',') {
        out.push(parse_quoted(item.trim())?);
    }
    Ok(out)
}

impl CompatMatrix {
    /// Load and parse `registries/pack-compat.toml` from `path`.
    pub fn load(path: &Path) -> Result<Self> {
        let bytes = std::fs::read(path).map_err(|e| Refusal::io("read pack-compat.toml", &e))?;
        let text = String::from_utf8(bytes).map_err(|_| {
            Refusal::new(
                Rule::EmitGrammar,
                format!("{} is not UTF-8", path.display()),
                "keep registries/pack-compat.toml valid UTF-8",
            )
        })?;
        Self::parse(&text)
    }

    /// Parse `registries/pack-compat.toml` text.
    pub fn parse(text: &str) -> Result<Self> {
        let digest = b3(text.as_bytes());
        let mut schema = String::new();
        let mut blocks: Vec<Vec<(String, String)>> = Vec::new();
        let mut current: Option<Vec<(String, String)>> = None;

        for raw in text.lines() {
            let line = strip_comment(raw).trim();
            if line.is_empty() {
                continue;
            }
            if line == "[[migration]]" {
                if let Some(b) = current.take() {
                    blocks.push(b);
                }
                current = Some(Vec::new());
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                return Err(Refusal::new(
                    Rule::EmitGrammar,
                    format!("pack-compat.toml: malformed line {line:?}"),
                    "use key = value lines in registries/pack-compat.toml",
                ));
            };
            let key = k.trim().to_owned();
            let val = v.trim().to_owned();
            if let Some(ref mut b) = current {
                b.push((key, val));
            } else if key == "schema" {
                schema = parse_quoted(&val)?;
            }
        }
        if let Some(b) = current {
            blocks.push(b);
        }
        if schema != "fchem.pack-compat.v1" {
            return Err(Refusal::new(
                Rule::EmitGrammar,
                format!("pack-compat.toml: expected schema `fchem.pack-compat.v1`, got {schema:?}"),
                "use schema = \"fchem.pack-compat.v1\"",
            ));
        }

        let mut entries = Vec::with_capacity(blocks.len());
        for b in blocks {
            let get = |name: &str| -> Result<&str> {
                b.iter()
                    .find(|(k, _)| k == name)
                    .map(|(_, v)| v.as_str())
                    .ok_or_else(|| {
                        Refusal::new(
                            Rule::EmitGrammar,
                            format!("pack-compat.toml: migration missing `{name}`"),
                            "include all required fields on every [[migration]] entry",
                        )
                    })
            };
            let mode = match parse_quoted(get("mode")?)?.as_str() {
                "lossless" => MigrationMode::Lossless,
                "lossy" => MigrationMode::Lossy,
                other => {
                    return Err(Refusal::new(
                        Rule::EmitGrammar,
                        format!("pack-compat.toml: unknown mode {other:?}"),
                        "set mode to \"lossless\" or \"lossy\"",
                    ));
                }
            };
            let bidirectional = match get("bidirectional")? {
                "true" => true,
                "false" => false,
                other => {
                    return Err(Refusal::new(
                        Rule::EmitGrammar,
                        format!("pack-compat.toml: invalid bidirectional {other:?}"),
                        "set bidirectional to true or false",
                    ));
                }
            };
            if mode == MigrationMode::Lossy && bidirectional {
                return Err(Refusal::new(
                    Rule::EmitGrammar,
                    "pack-compat.toml: a lossy migration cannot be bidirectional",
                    "lossy migrations run one way only",
                ));
            }
            entries.push(MigrationEntry {
                extension: parse_quoted(get("extension")?)?,
                from_schema: parse_quoted(get("from_schema")?)?,
                to_schema: parse_quoted(get("to_schema")?)?,
                mode,
                bidirectional,
                dropped_fields: parse_str_array(get("dropped_fields")?)?,
                withdrawn_permissions: parse_str_array(get("withdrawn_permissions")?)?,
                retained_summary: parse_quoted(get("retained_summary")?)?,
            });
        }
        Ok(Self {
            schema,
            entries,
            digest,
        })
    }

    /// Look up a supported `(from_schema, to_schema)` pair (honouring bidirectional lossless entries).
    pub fn find(&self, from_schema: &str, to_schema: &str) -> Option<&MigrationEntry> {
        self.entries.iter().find(|e| {
            (e.from_schema == from_schema && e.to_schema == to_schema)
                || (e.bidirectional && e.from_schema == to_schema && e.to_schema == from_schema)
        })
    }

    /// Migrate `payload` from `from_schema` to `to_schema`.
    ///
    /// - Unlisted pair -> refuses `FCHEM-DATA-EXTENSION-MISSING`.
    /// - Lossless pair -> rewrites schema header line preserving every body line verbatim (exact byte round-trip).
    /// - Lossy pair -> strips lossy rows (e.g., `covariance\t` rows on uncertainty downgrade; extension part lines
    ///   on composite legacy downgrade) and returns [`MigrationOutcome::Lossy`] with a full [`LossReport`].
    pub fn migrate(
        &self,
        pack_id: &PackId,
        original_composite_digest: [u8; 32],
        from_schema: &str,
        to_schema: &str,
        payload: &[u8],
    ) -> Result<MigrationOutcome> {
        let Some(entry) = self.find(from_schema, to_schema) else {
            return Err(Refusal::new(
                Rule::ExtensionMissing,
                format!(
                    "{pack_id}: unlisted schema migration pair `{from_schema}` -> `{to_schema}`"
                ),
                "register supported schema migration pairs in registries/pack-compat.toml",
            ));
        };
        let text = std::str::from_utf8(payload).map_err(|_| {
            Refusal::new(
                Rule::EmitGrammar,
                format!("{pack_id}: payload for `{from_schema}` is not UTF-8"),
                "supply canonical UTF-8 extension payload bytes",
            )
        })?;
        let mut lines = text.split('\n');
        let Some(first) = lines.next() else {
            return Err(Refusal::new(
                Rule::EmitGrammar,
                format!("{pack_id}: empty payload for `{from_schema}`"),
                "include the schema header line",
            ));
        };
        if first != from_schema {
            return Err(Refusal::new(
                Rule::EmitGrammar,
                format!(
                    "{pack_id}: payload header `{first}` disagrees with declared source schema `{from_schema}`"
                ),
                "pass matching source schema and payload",
            ));
        }

        match entry.mode {
            MigrationMode::Lossless => {
                let mut out = String::with_capacity(text.len() + to_schema.len());
                out.push_str(to_schema);
                for rest in lines {
                    out.push('\n');
                    out.push_str(rest);
                }
                Ok(MigrationOutcome::Lossless {
                    bytes: out.into_bytes(),
                })
            }
            MigrationMode::Lossy => {
                let mut kept = vec![to_schema.to_owned()];
                for rest in lines {
                    let drop_line = match to_schema {
                        "fchem.uncertainty-ext.v0-marginal" => rest.starts_with("covariance\t"),
                        "fchem.protocol-ext.v0-untyped" => {
                            rest.starts_with("protocol_id\t")
                                || rest.starts_with("extraction_convention\t")
                                || rest.starts_with("instrument_axis\t")
                        }
                        "fchem.composite-manifest.v0-legacy" => {
                            rest.starts_with("part\tuncertainty_ext\t")
                                || rest.starts_with("part\tprotocol_ext\t")
                                || rest.starts_with("part\tprovenance_ext\t")
                                || rest.starts_with("part\trights_ext\t")
                        }
                        _ => false,
                    };
                    if !drop_line {
                        kept.push(rest.to_owned());
                    }
                }
                let out_bytes = kept.join("\n").into_bytes();
                let loss_report = LossReport {
                    pack_id: pack_id.clone(),
                    original_composite_digest,
                    target_schema: Some(to_schema.to_owned()),
                    dropped: vec![DroppedExtension {
                        extension: entry.extension.clone(),
                        original_schema: from_schema.to_owned(),
                        dropped_fields: entry.dropped_fields.clone(),
                        withdrawn_permissions: entry.withdrawn_permissions.clone(),
                        retained_summary: entry.retained_summary.clone(),
                    }],
                    summary: format!(
                        "{}: {} -> {} ({})",
                        entry.extension, from_schema, to_schema, entry.retained_summary
                    ),
                };
                Ok(MigrationOutcome::Lossy {
                    bytes: out_bytes,
                    loss_report,
                })
            }
        }
    }
}

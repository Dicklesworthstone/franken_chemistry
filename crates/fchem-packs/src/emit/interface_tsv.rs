//! `interface-tsv-v1` (FSINTPK) reader, writer and compiler through `fs_matdb::NormalizedInterfacePack::new`
//! (BD-127.02; plan §32.1, §32.7 items 1–2, ADR-016.13).
//!
//! Family limits (§32.1 FACT): the material claim grammar plus **exactly one** `surface_a`, `surface_b`, and
//! `context`; an ordered pair (`surface_a` != `surface_b` swap changes identity); history is identity.

use crate::emit::material_tsv::{self, MANIFEST_FILE, MaterialPack, SOURCE_FILE, TsvFiles};
use crate::refusal::{Refusal, Result, Rule};
use fs_matdb::{MaterialStateId, NormalizedInterfacePack, SurfaceSpec, SystemContext};
use std::collections::BTreeMap;

/// Interface TSV source file written beside `manifest.tsv` and `properties.tsv`.
pub const INTERFACE_FILE: &str = "interface.tsv";

/// How `interface.tsv` writes a context without a third body.
const NO_THIRD_BODY: &str = "-";

/// Uncompiled interface-system pack specification.
#[derive(Clone, Debug, PartialEq)]
pub struct InterfacePackSpec {
    pub material: MaterialPack,
    pub surface_a: SurfaceSpec,
    pub surface_b: SurfaceSpec,
    pub context: SystemContext,
}

/// Compiled `interface-tsv-v1` pack alongside its header and TSV envelope.
#[derive(Clone, Debug, PartialEq)]
pub struct CompiledInterfacePack {
    pub spec: InterfacePackSpec,
    pub pack: NormalizedInterfacePack,
    pub tsv: TsvFiles,
}

fn grammar(where_: &str, why: impl Into<String>) -> Refusal {
    Refusal::new(
        Rule::EmitGrammar,
        format!("{where_}: {}", why.into()),
        "supply exactly one surface_a, one surface_b, and one context row conforming to interface-tsv-v1",
    )
}

fn clean_field(value: &str, label: &str) -> Result<String> {
    if value.trim().is_empty() {
        return Err(grammar(label, "field must not be blank"));
    }
    if value.chars().any(|c| c == '\t' || c == '\n' || c == '\r' || c.is_control()) {
        return Err(grammar(label, "control or tab character in interface TSV field"));
    }
    Ok(value.to_owned())
}

fn validate_surface(label: &str, s: &SurfaceSpec) -> Result<()> {
    clean_field(&s.material.chemistry, &format!("{label}.chemistry"))?;
    clean_field(&s.material.phase, &format!("{label}.phase"))?;
    clean_field(&s.material.process, &format!("{label}.process"))?;
    clean_field(&s.texture_frame, &format!("{label}.texture_frame"))?;
    Ok(())
}

fn validate_context(c: &SystemContext) -> Result<()> {
    clean_field(&c.medium, "context.medium")?;
    if let Some(tb) = &c.third_body {
        clean_field(tb, "context.third_body")?;
        if tb == NO_THIRD_BODY {
            return Err(grammar(
                "context.third_body",
                "a third body named \"-\" would read back as no third body",
            ));
        }
    }
    clean_field(&c.environment, "context.environment")?;
    clean_field(&c.history, "context.history")?;
    Ok(())
}

/// Write `spec` into canonical `interface-tsv-v1` TSV files (`manifest.tsv`, `properties.tsv`, `interface.tsv`)
/// at the lowest carrying manifest version (`v1`).
pub fn write(spec: &InterfacePackSpec) -> Result<TsvFiles> {
    validate_surface("surface_a", &spec.surface_a)?;
    validate_surface("surface_b", &spec.surface_b)?;
    validate_context(&spec.context)?;

    let mut mat_tsv = material_tsv::write(&spec.material)?;
    let mut iface = String::from("fchem.interface-tsv.v1\n");
    for (tag, surf) in [("surface_a", &spec.surface_a), ("surface_b", &spec.surface_b)] {
        iface.push_str(&format!(
            "{tag}\t{}\t{}\t{}\t{}\t{}\n",
            surf.material.chemistry,
            surf.material.phase,
            surf.material.process,
            surf.material.revision,
            surf.texture_frame,
        ));
    }
    iface.push_str(&format!(
        "context\t{}\t{}\t{}\t{}\n",
        spec.context.medium,
        spec.context.third_body.as_deref().unwrap_or(NO_THIRD_BODY),
        spec.context.environment,
        spec.context.history,
    ));
    mat_tsv
        .files
        .insert(INTERFACE_FILE.to_owned(), iface.into_bytes());
    Ok(mat_tsv)
}

/// Parse `interface.tsv` enforcing §32.1's exact-one rule for `surface_a`, `surface_b`, and `context`.
pub fn parse_interface_tsv(bytes: &[u8]) -> Result<(SurfaceSpec, SurfaceSpec, SystemContext)> {
    let text = std::str::from_utf8(bytes).map_err(|_| grammar(INTERFACE_FILE, "not UTF-8"))?;
    let mut lines = text.lines();
    if lines.next() != Some("fchem.interface-tsv.v1") {
        return Err(grammar(
            INTERFACE_FILE,
            "missing or unknown schema header (expected fchem.interface-tsv.v1)",
        ));
    }
    let mut surface_a: Option<SurfaceSpec> = None;
    let mut surface_b: Option<SurfaceSpec> = None;
    let mut context: Option<SystemContext> = None;

    for (idx, raw) in lines.enumerate() {
        let lineno = idx + 2;
        if raw.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = raw.split('\t').collect();
        match cols.first().copied() {
            Some("surface_a") => {
                if surface_a.is_some() {
                    return Err(grammar(
                        INTERFACE_FILE,
                        format!("line {lineno}: duplicate surface_a row (interface-tsv-v1 allows exactly one)"),
                    ));
                }
                surface_a = Some(parse_surface_cols("surface_a", lineno, &cols)?);
            }
            Some("surface_b") => {
                if surface_b.is_some() {
                    return Err(grammar(
                        INTERFACE_FILE,
                        format!("line {lineno}: duplicate surface_b row (interface-tsv-v1 allows exactly one)"),
                    ));
                }
                surface_b = Some(parse_surface_cols("surface_b", lineno, &cols)?);
            }
            Some("context") => {
                if context.is_some() {
                    return Err(grammar(
                        INTERFACE_FILE,
                        format!("line {lineno}: duplicate context row (interface-tsv-v1 allows exactly one)"),
                    ));
                }
                if cols.len() != 5 {
                    return Err(grammar(
                        INTERFACE_FILE,
                        format!("line {lineno}: context expects 5 tab-separated columns, got {}", cols.len()),
                    ));
                }
                let third_body = if cols[2] == NO_THIRD_BODY {
                    None
                } else {
                    Some(clean_field(cols[2], "context.third_body")?)
                };
                let c = SystemContext {
                    medium: clean_field(cols[1], "context.medium")?,
                    third_body,
                    environment: clean_field(cols[3], "context.environment")?,
                    history: clean_field(cols[4], "context.history")?,
                };
                validate_context(&c)?;
                context = Some(c);
            }
            Some(other) => {
                return Err(grammar(
                    INTERFACE_FILE,
                    format!("line {lineno}: unknown interface record kind {other:?}"),
                ));
            }
            None => {}
        }
    }

    let sa = surface_a.ok_or_else(|| {
        grammar(INTERFACE_FILE, "missing mandatory surface_a row (exactly one required)")
    })?;
    let sb = surface_b.ok_or_else(|| {
        grammar(INTERFACE_FILE, "missing mandatory surface_b row (exactly one required)")
    })?;
    let ctx = context.ok_or_else(|| {
        grammar(INTERFACE_FILE, "missing mandatory context row (exactly one required)")
    })?;
    Ok((sa, sb, ctx))
}

fn parse_surface_cols(tag: &str, lineno: usize, cols: &[&str]) -> Result<SurfaceSpec> {
    if cols.len() != 6 {
        return Err(grammar(
            INTERFACE_FILE,
            format!("line {lineno}: {tag} expects 6 tab-separated columns, got {}", cols.len()),
        ));
    }
    let rev: u32 = cols[4].parse().map_err(|_| {
        grammar(
            INTERFACE_FILE,
            format!("line {lineno}: {tag}.revision {:?} is not a u32", cols[4]),
        )
    })?;
    let surf = SurfaceSpec {
        material: MaterialStateId {
            chemistry: clean_field(cols[1], &format!("{tag}.chemistry"))?,
            phase: clean_field(cols[2], &format!("{tag}.phase"))?,
            process: clean_field(cols[3], &format!("{tag}.process"))?,
            revision: rev,
        },
        texture_frame: clean_field(cols[5], &format!("{tag}.texture_frame"))?,
    };
    validate_surface(tag, &surf)?;
    Ok(surf)
}

/// Read `interface-tsv-v1` TSV files and compile through `fs_matdb::NormalizedInterfacePack::new` (`FSINTPK`).
pub fn read_and_compile(tsv: &TsvFiles) -> Result<CompiledInterfacePack> {
    let iface_bytes = tsv
        .files
        .get(INTERFACE_FILE)
        .ok_or_else(|| grammar(INTERFACE_FILE, "missing interface.tsv in interface-tsv-v1 pack"))?;
    let (surface_a, surface_b, context) = parse_interface_tsv(iface_bytes)?;

    let mut mat_files = BTreeMap::new();
    for key in [MANIFEST_FILE, SOURCE_FILE] {
        if let Some(b) = tsv.files.get(key) {
            mat_files.insert(key.to_owned(), b.clone());
        }
    }
    let material = material_tsv::read(&TsvFiles { files: mat_files })?;
    let pack = NormalizedInterfacePack::new(
        surface_a.clone(),
        surface_b.clone(),
        context.clone(),
        material.pack.clone(),
    )
    .map_err(|e| grammar("NormalizedInterfacePack::new", format!("fs-matdb refused interface pack: {e}")))?;

    // Verify self-consistency via `from_bytes_verified`.
    let bytes = pack.to_bytes();
    let expected = pack.content_hash();
    let decoded = NormalizedInterfacePack::from_bytes_verified(expected, &bytes)
        .map_err(|e| grammar("NormalizedInterfacePack::from_bytes_verified", format!("round-trip verification failed: {e}")))?;
    if decoded != pack {
        return Err(grammar(
            "NormalizedInterfacePack::from_bytes_verified",
            "re-decoded interface pack does not equal compiled pack",
        ));
    }

    Ok(CompiledInterfacePack {
        spec: InterfacePackSpec {
            material,
            surface_a,
            surface_b,
            context,
        },
        pack,
        tsv: tsv.clone(),
    })
}

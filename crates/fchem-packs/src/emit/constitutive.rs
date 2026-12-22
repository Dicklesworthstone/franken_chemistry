//! `constitutive-v1` (FSMODPK) reader, writer and compiler through `fs_matdb::NormalizedModelPack::new`
//! (BD-127.03; plan §32.1, §32.7 items 1–2, ADR-016.13).
//!
//! Family limits (§32.1 FACT): arbitrary law id and version; `<= 128` models, `<= 128` parameters,
//! `<= 32` axes; parameters in **linear** units (log-unit parameters refused with `FCHEM-DATA-EMIT-GRAMMAR`);
//! evaluator owned by the consumer.
//!
//! The TSV is FrankenSim's own grammar at the pinned rev (`xtask/src/matdb_pack/constitutive.rs`): a v1 manifest with
//! one `constitutive-v1` source, headed `frankensim.constitutive-source.v1`, with tab-separated rows
//!
//! ```text
//! model      <id>  <law>   <law version>  <state version>  zero|declared  bounded|unconstrained
//! parameter  <id>  <name>  <number>  <unit>
//! validity   <id>  <axis>  <lower>   <upper>  <unit>
//! ```
//!
//! The writer sorts models by id and writes coherent SI; the compiled pack is what reading that TSV yields, and writing
//! it again gives the same bytes. A pack has one citation and one licence, both in the manifest: the grammar has no
//! place for a card's own, so a card under another licence is refused. The compiler identity and hash domains are this
//! crate's, not xtask's, so a pack stays `parity-unverified` until the pinned xtask has compiled the same TSV.

use crate::emit::material_tsv::{
    self, MANIFEST_FILE, PackHeader, TsvFiles, identifier, manifest_text, number,
};
use crate::pack::{frame, units};
use crate::refusal::{Refusal, Result, Rule};
use fs_blake3::{ContentHash, hash_domain};
use fs_evidence::ValidityDomain;
use fs_matdb::{
    ConstitutiveModelCard, InitialStatePolicy, LawId, LawParameter, MODEL_PACK_TARGET_BASIS,
    ModelNormalizationReceipt, ModelNormalizationTarget, NormalizedModelPack, Provenance,
    ValidityBoundSide,
};
use fs_qty::Dims;
use std::collections::{BTreeMap, BTreeSet};

/// Model TSV source file written beside `manifest.tsv`.
pub const MODELS_FILE: &str = "models.tsv";
/// Compiler identity recorded in compiled `NormalizedModelPack` artifacts.
pub const MODEL_COMPILER_ID: &str = "fchem-packs-constitutive-v1-reader/2";
const PROFILE: &str = "constitutive-v1";
const SOURCE_SCHEMA: &str = "frankensim.constitutive-source.v1";

/// §32.1 family limits for `constitutive-v1`.
pub const MAX_CONSTITUTIVE_MODELS: usize = 128;
pub const MAX_CONSTITUTIVE_PARAMETERS: usize = 128;
pub const MAX_CONSTITUTIVE_AXES: usize = 32;

const MODEL_LITERAL_DOMAIN: &str = "org.franken-chemistry.packs.constitutive-v1.literal.v1";

/// Whether a parameter is declared in linear units (required by §32.1) or log units (refused).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParameterScale {
    Linear,
    Log,
}

/// One dimensioned parameter of a constitutive model card.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelParamSpec {
    pub name: String,
    pub value: f64,
    pub unit: String,
    pub dims: Dims,
    pub scale: ParameterScale,
}

/// One validity axis bound of a constitutive model card.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelAxisSpec {
    pub axis: String,
    pub lo: f64,
    pub hi: f64,
    pub unit: String,
    pub dims: Dims,
}

/// One constitutive model card specification (e.g., Prony, WLF, GAB, mechanism card).
#[derive(Clone, Debug, PartialEq)]
pub struct ModelCardSpec {
    /// The card's name in its pack; the compiled card cites `<citation> [model:<id>]`.
    pub id: String,
    pub law_id: String,
    pub law_version: u32,
    pub state_schema_version: u32,
    pub initial_state: InitialStatePolicy,
    pub parameters: Vec<ModelParamSpec>,
    /// Empty for a card whose validity is unconstrained.
    pub axes: Vec<ModelAxisSpec>,
    /// Must be the header's licence.
    pub licence: String,
}

/// Complete `constitutive-v1` pack specification.
#[derive(Clone, Debug, PartialEq)]
pub struct ConstitutivePackSpec {
    pub header: PackHeader,
    pub models: Vec<ModelCardSpec>,
}

/// Compiled `constitutive-v1` pack alongside the specification and TSV it was read from.
#[derive(Clone, Debug, PartialEq)]
pub struct CompiledConstitutivePack {
    pub spec: ConstitutivePackSpec,
    pub pack: NormalizedModelPack,
    pub tsv: TsvFiles,
}

fn family_limit(why: impl Into<String>) -> Refusal {
    Refusal::new(
        Rule::EmitFamilyLimit,
        why,
        "stay within constitutive-v1 §32.1 limits (<=128 models, <=128 parameters, <=32 axes) or split the pack",
    )
}

fn grammar(where_: &str, why: impl Into<String>) -> Refusal {
    Refusal::new(
        Rule::EmitGrammar,
        format!("{where_}: {}", why.into()),
        "supply valid linear-unit constitutive-v1 parameters, finite bounds, and non-blank law/source identifiers",
    )
}

fn is_log_unit_token(unit: &str) -> bool {
    let lower = unit.trim().to_ascii_lowercase();
    lower.starts_with("log")
        || lower.starts_with("ln(")
        || lower.starts_with("ln ")
        || lower == "ln"
        || lower == "decade"
        || lower == "decades"
        || lower == "db"
        || lower.contains("log10")
        || lower.contains("log_10")
        || lower.contains("log2")
}

fn clean_token(s: &str, label: &str) -> Result<()> {
    if s.trim().is_empty() {
        return Err(grammar(label, "must not be blank"));
    }
    if s.chars()
        .any(|c| c == '\t' || c == '\n' || c == '\r' || c.is_control())
    {
        return Err(grammar(
            label,
            "must not contain tabs or control characters",
        ));
    }
    Ok(())
}

/// Validate §32.1 limits and linear-unit grammar for `spec`.
pub fn lint_spec(spec: &ConstitutivePackSpec) -> Result<()> {
    clean_token(&spec.header.pack_id, "header.pack_id")?;
    clean_token(&spec.header.citation, "header.citation")?;
    clean_token(&spec.header.licence, "header.licence")?;
    clean_token(
        &spec.header.redistribution_terms,
        "header.redistribution_terms",
    )?;

    if spec.models.is_empty() {
        return Err(grammar(
            "models",
            "constitutive-v1 pack requires at least one model card",
        ));
    }
    if spec.models.len() > MAX_CONSTITUTIVE_MODELS {
        return Err(family_limit(format!(
            "constitutive-v1 model count {} exceeds §32.1 limit of {MAX_CONSTITUTIVE_MODELS}",
            spec.models.len()
        )));
    }

    let mut ids = BTreeSet::new();
    let mut total_params = 0usize;
    let mut distinct_axes: BTreeSet<String> = BTreeSet::new();
    for (idx, m) in spec.models.iter().enumerate() {
        identifier(&m.id, &format!("models[{idx}].id"))?;
        identifier(&m.law_id, &format!("models[{idx}].law_id"))?;
        if !ids.insert(m.id.as_str()) {
            return Err(grammar("models", format!("duplicate model id {:?}", m.id)));
        }
        if m.licence != spec.header.licence {
            return Err(grammar(
                &format!("models[{idx}].licence"),
                format!(
                    "model {} is under {:?} but the pack is under {:?}; one licence per pack",
                    m.id, m.licence, spec.header.licence
                ),
            ));
        }
        if m.parameters.is_empty() {
            return Err(grammar(
                &format!("models[{idx}]"),
                "model card requires at least one parameter",
            ));
        }
        if m.parameters.len() > MAX_CONSTITUTIVE_PARAMETERS {
            return Err(family_limit(format!(
                "model {} parameter count {} exceeds §32.1 limit of {MAX_CONSTITUTIVE_PARAMETERS}",
                m.law_id,
                m.parameters.len()
            )));
        }
        total_params += m.parameters.len();
        if total_params > MAX_CONSTITUTIVE_PARAMETERS {
            return Err(family_limit(format!(
                "constitutive-v1 total parameter count {total_params} exceeds §32.1 limit of {MAX_CONSTITUTIVE_PARAMETERS}"
            )));
        }
        let mut seen_params = BTreeSet::new();
        for p in &m.parameters {
            identifier(&p.name, &format!("models[{idx}].param.name"))?;
            clean_token(&p.unit, &format!("models[{idx}].param.unit"))?;
            if !seen_params.insert(p.name.as_str()) {
                return Err(grammar(
                    &format!("models[{idx}].param"),
                    format!("duplicate parameter {:?}", p.name),
                ));
            }
            if !p.value.is_finite() {
                return Err(Refusal::new(
                    Rule::NonFinite,
                    format!("parameter {} has non-finite value", p.name),
                    "supply a finite binary64 parameter value",
                ));
            }
            if p.scale == ParameterScale::Log || is_log_unit_token(&p.unit) {
                return Err(grammar(
                    &format!("models[{idx}].param.{}", p.name),
                    format!(
                        "parameter {:?} given in log units ({:?}); constitutive-v1 requires linear units (§32.1)",
                        p.name, p.unit
                    ),
                ));
            }
        }
        let mut seen_axes = BTreeSet::new();
        for a in &m.axes {
            identifier(&a.axis, &format!("models[{idx}].axis"))?;
            clean_token(&a.unit, &format!("models[{idx}].axis.unit"))?;
            if !seen_axes.insert(a.axis.as_str()) {
                return Err(grammar(
                    &format!("models[{idx}].axis"),
                    format!("duplicate validity axis {:?}", a.axis),
                ));
            }
            if !a.lo.is_finite() || !a.hi.is_finite() {
                return Err(Refusal::new(
                    Rule::NonFinite,
                    format!("axis {} has non-finite validity bound", a.axis),
                    "supply finite lower and upper validity bounds",
                ));
            }
            if a.lo > a.hi {
                return Err(grammar(
                    &format!("models[{idx}].axis.{}", a.axis),
                    format!("validity lower bound {} exceeds upper bound {}", a.lo, a.hi),
                ));
            }
            distinct_axes.insert(a.axis.clone());
            if distinct_axes.len() > MAX_CONSTITUTIVE_AXES {
                return Err(family_limit(format!(
                    "constitutive-v1 axis count {} exceeds §32.1 limit of {MAX_CONSTITUTIVE_AXES}",
                    distinct_axes.len()
                )));
            }
        }
        if m.axes.len() > MAX_CONSTITUTIVE_AXES {
            return Err(family_limit(format!(
                "model {} axis count {} exceeds §32.1 limit of {MAX_CONSTITUTIVE_AXES}",
                m.law_id,
                m.axes.len()
            )));
        }
    }
    Ok(())
}

/// `value unit` in coherent SI. The unit must parse, and to the dimensions the card declares: an unknown unit is never
/// read as SI.
fn coherent(at: &str, value: f64, unit: &str, declared: Dims) -> Result<f64> {
    let parsed = units::parse_unit(unit)?;
    if parsed.dims != declared {
        return Err(grammar(
            at,
            format!(
                "unit {unit:?} has dimensions {:?} but the card declares {:?}",
                parsed.dims.0, declared.0
            ),
        ));
    }
    let si = if parsed.is_coherent() {
        value
    } else {
        value * parsed.scale_f64()
    };
    if !si.is_finite() || (si == 0.0 && value != 0.0) {
        return Err(Refusal::new(
            Rule::Overflow,
            format!("{at}: {value} {unit:?} is outside f64 in SI"),
            "write the value in a unit nearer its magnitude",
        ));
    }
    // The grammar forbids a signed zero.
    Ok(if si == 0.0 { 0.0 } else { si })
}

/// Write `spec` as `constitutive-v1` TSV (`manifest.tsv` and `models.tsv`), in an order fixed by names.
pub fn write(spec: &ConstitutivePackSpec) -> Result<TsvFiles> {
    lint_spec(spec)?;
    let manifest = manifest_text(&spec.header, MODELS_FILE, PROFILE)?;
    let mut body = format!("{SOURCE_SCHEMA}\n");
    let mut models: Vec<&ModelCardSpec> = spec.models.iter().collect();
    models.sort_by(|a, b| a.id.cmp(&b.id));
    for m in models {
        let initial = match m.initial_state {
            InitialStatePolicy::ZeroInternalState => "zero",
            InitialStatePolicy::RequiresDeclaredState => "declared",
        };
        let validity = if m.axes.is_empty() {
            "unconstrained"
        } else {
            "bounded"
        };
        body.push_str(&format!(
            "model\t{}\t{}\t{}\t{}\t{initial}\t{validity}\n",
            m.id, m.law_id, m.law_version, m.state_schema_version
        ));
        let mut parameters: Vec<&ModelParamSpec> = m.parameters.iter().collect();
        parameters.sort_by(|a, b| a.name.cmp(&b.name));
        for p in parameters {
            let at = format!("{}.{}", m.id, p.name);
            body.push_str(&format!(
                "parameter\t{}\t{}\t{}\t{}\n",
                m.id,
                p.name,
                number(coherent(&at, p.value, &p.unit, p.dims)?),
                units::si_unit(p.dims)
            ));
        }
        let mut axes: Vec<&ModelAxisSpec> = m.axes.iter().collect();
        axes.sort_by(|a, b| a.axis.cmp(&b.axis));
        for a in axes {
            let at = format!("{}.{}", m.id, a.axis);
            body.push_str(&format!(
                "validity\t{}\t{}\t{}\t{}\t{}\n",
                m.id,
                a.axis,
                number(coherent(&at, a.lo, &a.unit, a.dims)?),
                number(coherent(&at, a.hi, &a.unit, a.dims)?),
                units::si_unit(a.dims)
            ));
        }
    }
    let mut files = BTreeMap::new();
    files.insert(MANIFEST_FILE.to_owned(), manifest.into_bytes());
    files.insert(MODELS_FILE.to_owned(), body.into_bytes());
    Ok(TsvFiles { files })
}

/// One number as the source writes it, and its value in SI.
struct Quantity {
    source: f64,
    si: f64,
    unit: String,
    scale: f64,
    dims: Dims,
    literal: ContentHash,
}

fn quantity(at: &str, token: &str, unit: &str) -> Result<Quantity> {
    let source = units::parse_number(token)?;
    let mantissa = token.split(['e', 'E']).next().unwrap_or(token);
    if source == 0.0
        && (token.starts_with('-') || mantissa.bytes().any(|b| matches!(b, b'1'..=b'9')))
    {
        return Err(grammar(
            at,
            format!("number {token:?} is a signed zero or underflows to zero"),
        ));
    }
    let parsed = units::parse_unit(unit)?;
    let mut literal = Vec::new();
    frame(&mut literal, token.as_bytes());
    frame(&mut literal, unit.as_bytes());
    Ok(Quantity {
        source,
        si: coherent(at, source, unit, parsed.dims)?,
        unit: unit.to_owned(),
        scale: parsed.scale_f64(),
        dims: parsed.dims,
        literal: hash_domain(MODEL_LITERAL_DOMAIN, &literal),
    })
}

/// One `model` row with the rows that name it.
struct RawModel {
    spec: ModelCardSpec,
    bounded: bool,
    parameters: BTreeMap<String, Quantity>,
    axes: BTreeMap<String, (Quantity, Quantity)>,
}

fn version(raw: &str, at: &str) -> Result<u32> {
    raw.parse::<u32>()
        .ok()
        .filter(|v| v.to_string() == raw)
        .ok_or_else(|| grammar(at, format!("{raw:?} is not a canonical u32")))
}

/// The models of one source file. Rows may come in any order; a row for a model that no `model` row declares refuses.
fn parse_source(name: &str, bytes: &[u8], licence: &str) -> Result<BTreeMap<String, RawModel>> {
    let mut lines = material_tsv::text(bytes, name)?.lines();
    if lines.next() != Some(SOURCE_SCHEMA) {
        return Err(grammar(
            name,
            format!("the first line is not {SOURCE_SCHEMA}"),
        ));
    }
    let mut models: BTreeMap<String, RawModel> = BTreeMap::new();
    let mut parameters = Vec::new();
    let mut axes = Vec::new();
    for (n, line) in lines.enumerate() {
        let at = format!("{name}:{}", n + 2);
        let f: Vec<&str> = line.split('\t').collect();
        match f[..] {
            [
                "model",
                id,
                law,
                law_version,
                state_version,
                initial,
                validity,
            ] => {
                let initial_state = match initial {
                    "zero" => InitialStatePolicy::ZeroInternalState,
                    "declared" => InitialStatePolicy::RequiresDeclaredState,
                    other => {
                        return Err(grammar(
                            &at,
                            format!("initial state {other:?} is not zero or declared"),
                        ));
                    }
                };
                let bounded = match validity {
                    "bounded" => true,
                    "unconstrained" => false,
                    other => {
                        return Err(grammar(
                            &at,
                            format!("validity {other:?} is not bounded or unconstrained"),
                        ));
                    }
                };
                let model = RawModel {
                    spec: ModelCardSpec {
                        id: identifier(id, &at)?,
                        law_id: identifier(law, &at)?,
                        law_version: version(law_version, &at)?,
                        state_schema_version: version(state_version, &at)?,
                        initial_state,
                        parameters: Vec::new(),
                        axes: Vec::new(),
                        licence: licence.to_owned(),
                    },
                    bounded,
                    parameters: BTreeMap::new(),
                    axes: BTreeMap::new(),
                };
                if models.insert(id.to_owned(), model).is_some() {
                    return Err(grammar(&at, format!("duplicate model id {id:?}")));
                }
            }
            ["parameter", id, parameter, token, unit] => {
                parameters.push((
                    at.clone(),
                    id,
                    identifier(parameter, &at)?,
                    quantity(&at, token, unit)?,
                ));
            }
            ["validity", id, axis, lower, upper, unit] => {
                axes.push((
                    at.clone(),
                    id,
                    identifier(axis, &at)?,
                    (quantity(&at, lower, unit)?, quantity(&at, upper, unit)?),
                ));
            }
            _ => {
                return Err(grammar(
                    &at,
                    format!("{line:?} is not a model, parameter or validity row"),
                ));
            }
        }
    }
    let undeclared = |at: &str, id: &str| grammar(at, format!("no model row declares {id:?}"));
    for (at, id, parameter, q) in parameters {
        let model = models.get_mut(id).ok_or_else(|| undeclared(&at, id))?;
        model.spec.parameters.push(ModelParamSpec {
            name: parameter.clone(),
            value: q.source,
            unit: q.unit.clone(),
            dims: q.dims,
            scale: ParameterScale::Linear,
        });
        model.parameters.insert(parameter, q);
    }
    for (at, id, axis, (lower, upper)) in axes {
        let model = models.get_mut(id).ok_or_else(|| undeclared(&at, id))?;
        model.spec.axes.push(ModelAxisSpec {
            axis: axis.clone(),
            lo: lower.source,
            hi: upper.source,
            unit: lower.unit.clone(),
            dims: lower.dims,
        });
        model.axes.insert(axis, (lower, upper));
    }
    for (id, model) in &models {
        if model.bounded == model.axes.is_empty() {
            return Err(grammar(
                id,
                "a bounded model needs a validity row and an unconstrained one has none",
            ));
        }
    }
    Ok(models)
}

/// Read `constitutive-v1` TSV files and compile them through `fs_matdb::NormalizedModelPack::new` (`FSMODPK`).
pub fn read_and_compile(tsv: &TsvFiles) -> Result<CompiledConstitutivePack> {
    let manifest = tsv
        .files
        .get(MANIFEST_FILE)
        .ok_or_else(|| grammar(MANIFEST_FILE, "missing"))?;
    let m = material_tsv::parse_manifest(manifest, PROFILE)?;
    if !m.properties.is_empty() || !m.axes.is_empty() {
        return Err(grammar(
            MANIFEST_FILE,
            "property and axis mappings do not apply to a constitutive source",
        ));
    }
    if tsv.files.len() != 2 {
        return Err(grammar(
            "pack",
            "files other than the manifest and its one source",
        ));
    }
    let source = tsv
        .files
        .get(&m.source)
        .ok_or_else(|| grammar(&m.source, "declared source file missing"))?;
    let models = parse_source(&m.source, source, &m.licence)?;
    let spec = ConstitutivePackSpec {
        header: m.header(),
        models: models.values().map(|raw| raw.spec.clone()).collect(),
    };
    // Duplicate rows, the §32.1 caps and reversed bounds are refused here, before anything is built from them.
    lint_spec(&spec)?;

    let artifact = tsv.envelope();
    let sources: Vec<ContentHash> = BTreeSet::from([artifact, fs_blake3::hash_bytes(source)])
        .into_iter()
        .collect();
    let mut cards = Vec::with_capacity(models.len());
    let mut receipts = Vec::new();
    for (id, raw) in models {
        let mut validity = ValidityDomain::unconstrained();
        for (axis, (lower, upper)) in &raw.axes {
            validity = validity.with(axis.as_str(), lower.si, upper.si);
        }
        let parameters = raw
            .parameters
            .iter()
            .map(|(name, q)| {
                let value = LawParameter {
                    value: q.si,
                    dims: q.dims,
                };
                (name.clone(), value)
            })
            .collect();
        let card = ConstitutiveModelCard {
            law: LawId(raw.spec.law_id),
            law_version: raw.spec.law_version,
            parameters,
            state_schema_version: raw.spec.state_schema_version,
            initial_state: raw.spec.initial_state,
            validity,
            sources: sources.clone(),
            provenance: Provenance {
                source: format!("{} [model:{id}]", m.citation),
                license: m.licence.clone(),
                artifact: Some(artifact),
            },
        };
        let model = card.content_hash();
        for (parameter, q) in raw.parameters {
            receipts.push(receipt(
                ModelNormalizationTarget::Parameter { model, parameter },
                q,
            ));
        }
        for (axis, (lower, upper)) in raw.axes {
            for (side, q) in [
                (ValidityBoundSide::Lower, lower),
                (ValidityBoundSide::Upper, upper),
            ] {
                let axis = axis.clone();
                receipts.push(receipt(
                    ModelNormalizationTarget::ValidityBound { model, axis, side },
                    q,
                ));
            }
        }
        cards.push(card);
    }
    let pack = NormalizedModelPack::new(
        m.pack_id,
        MODEL_COMPILER_ID,
        artifact,
        m.terms,
        cards,
        receipts,
    )
    .map_err(|e| {
        grammar(
            "NormalizedModelPack::new",
            format!("fs-matdb refused model pack: {e}"),
        )
    })?;
    let decoded = NormalizedModelPack::from_bytes_verified(pack.content_hash(), &pack.to_bytes())
        .map_err(|e| {
        grammar(
            "NormalizedModelPack::from_bytes_verified",
            format!("round-trip verification failed: {e}"),
        )
    })?;
    if decoded != pack {
        return Err(grammar(
            "NormalizedModelPack::from_bytes_verified",
            "re-decoded model pack does not equal compiled pack",
        ));
    }
    Ok(CompiledConstitutivePack {
        spec,
        pack,
        tsv: tsv.clone(),
    })
}

/// The normalization receipt of one source number: `si = source * scale`.
fn receipt(target: ModelNormalizationTarget, q: Quantity) -> ModelNormalizationReceipt {
    ModelNormalizationReceipt::new(
        target,
        q.literal,
        q.dims,
        q.scale,
        0.0,
        q.unit,
        MODEL_PACK_TARGET_BASIS,
        None,
        None,
    )
}

/// [`write`] `spec`, then [`read_and_compile`] what it wrote. The TSV must reproduce itself through the reader.
pub fn write_and_compile(spec: &ConstitutivePackSpec) -> Result<CompiledConstitutivePack> {
    let tsv = write(spec)?;
    let compiled = read_and_compile(&tsv)?;
    if write(&compiled.spec)? != tsv {
        return Err(grammar(
            MODELS_FILE,
            "the TSV does not reproduce itself through the reader",
        ));
    }
    Ok(compiled)
}

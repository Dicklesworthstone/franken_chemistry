//! `constitutive-v1` (FSMODPK) reader, writer and compiler through `fs_matdb::NormalizedModelPack::new`
//! (BD-127.03; plan §32.1, §32.7 items 1–2, ADR-016.13).
//!
//! Family limits (§32.1 FACT): arbitrary law id and version; `<= 128` models, `<= 128` parameters,
//! `<= 32` axes; parameters in **linear** units (log-unit parameters refused with `FCHEM-DATA-EMIT-GRAMMAR`);
//! evaluator owned by the consumer.

use crate::emit::material_tsv::{MANIFEST_FILE, PackHeader, TsvFiles};
use crate::pack::units;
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
pub const MODEL_COMPILER_ID: &str = "fchem-packs-constitutive-v1-emitter/1";

/// §32.1 family limits for `constitutive-v1`.
pub const MAX_CONSTITUTIVE_MODELS: usize = 128;
pub const MAX_CONSTITUTIVE_PARAMETERS: usize = 128;
pub const MAX_CONSTITUTIVE_AXES: usize = 32;

const MODEL_LITERAL_DOMAIN: &str = "org.franken-chemistry.packs.constitutive-v1.literal.v1";
const MODEL_SOURCE_DOMAIN: &str = "org.franken-chemistry.packs.constitutive-v1.source.v1";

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
    pub law_id: String,
    pub law_version: u32,
    pub state_schema_version: u32,
    pub parameters: Vec<ModelParamSpec>,
    pub axes: Vec<ModelAxisSpec>,
    pub source_label: String,
    pub licence: String,
}

/// Complete `constitutive-v1` pack specification.
#[derive(Clone, Debug, PartialEq)]
pub struct ConstitutivePackSpec {
    pub header: PackHeader,
    pub models: Vec<ModelCardSpec>,
}

/// Compiled `constitutive-v1` pack alongside its TSV envelope and normalized receipts.
#[derive(Clone, Debug, PartialEq)]
pub struct CompiledConstitutivePack {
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
    if s.chars().any(|c| c == '\t' || c == '\n' || c == '\r' || c.is_control()) {
        return Err(grammar(label, "must not contain tabs or control characters"));
    }
    Ok(())
}

/// Validate §32.1 limits and linear-unit grammar for `spec`.
pub fn lint_spec(spec: &ConstitutivePackSpec) -> Result<()> {
    clean_token(&spec.header.pack_id, "header.pack_id")?;
    clean_token(&spec.header.citation, "header.citation")?;
    clean_token(&spec.header.licence, "header.licence")?;
    clean_token(&spec.header.redistribution_terms, "header.redistribution_terms")?;

    if spec.models.is_empty() {
        return Err(grammar("models", "constitutive-v1 pack requires at least one model card"));
    }
    if spec.models.len() > MAX_CONSTITUTIVE_MODELS {
        return Err(family_limit(format!(
            "constitutive-v1 model count {} exceeds §32.1 limit of {MAX_CONSTITUTIVE_MODELS}",
            spec.models.len()
        )));
    }

    let mut total_params = 0usize;
    let mut distinct_axes: BTreeSet<String> = BTreeSet::new();
    for (idx, m) in spec.models.iter().enumerate() {
        clean_token(&m.law_id, &format!("models[{idx}].law_id"))?;
        clean_token(&m.source_label, &format!("models[{idx}].source_label"))?;
        clean_token(&m.licence, &format!("models[{idx}].licence"))?;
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
            clean_token(&p.name, &format!("models[{idx}].param.name"))?;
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
            clean_token(&a.axis, &format!("models[{idx}].axis"))?;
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

fn dims_to_str(d: Dims) -> String {
    format!("{},{},{},{},{},{}", d.0[0], d.0[1], d.0[2], d.0[3], d.0[4], d.0[5])
}

/// Build one `ConstitutiveModelCard` and its complete `ModelNormalizationReceipt`s (linear coherent SI).
fn build_card_and_receipts(
    m: &ModelCardSpec,
) -> Result<(ConstitutiveModelCard, Vec<ModelNormalizationReceipt>)> {
    let mut parameters = BTreeMap::new();
    let mut param_meta = BTreeMap::new();
    for p in &m.parameters {
        let (si_val, scale_factor, target_dims) = convert_linear_to_si(p.value, &p.unit, p.dims)?;
        parameters.insert(
            p.name.clone(),
            LawParameter {
                value: si_val,
                dims: target_dims,
            },
        );
        param_meta.insert(p.name.clone(), (p.value, p.unit.clone(), scale_factor, target_dims));
    }

    let mut validity = ValidityDomain::unconstrained();
    let mut axis_meta = BTreeMap::new();
    for a in &m.axes {
        let (si_lo, scale_factor, target_dims) = convert_linear_to_si(a.lo, &a.unit, a.dims)?;
        let (si_hi, _, _) = convert_linear_to_si(a.hi, &a.unit, a.dims)?;
        validity = validity.with(a.axis.clone(), si_lo, si_hi);
        axis_meta.insert(a.axis.clone(), (a.lo, a.hi, a.unit.clone(), scale_factor, target_dims));
    }

    let source_hash = hash_domain(MODEL_SOURCE_DOMAIN, m.source_label.as_bytes());
    let card = ConstitutiveModelCard {
        law: LawId(m.law_id.clone()),
        law_version: m.law_version,
        parameters,
        state_schema_version: m.state_schema_version,
        initial_state: InitialStatePolicy::ZeroInternalState,
        validity,
        sources: vec![source_hash],
        provenance: Provenance {
            source: m.source_label.clone(),
            license: m.licence.clone(),
            artifact: Some(source_hash),
        },
    };

    let model_hash = card.content_hash();
    let mut receipts = Vec::new();
    for (name, (raw_val, raw_unit, scale_factor, target_dims)) in param_meta {
        receipts.push(ModelNormalizationReceipt::new(
            ModelNormalizationTarget::Parameter {
                model: model_hash,
                parameter: name.clone(),
            },
            hash_domain(
                MODEL_LITERAL_DOMAIN,
                format!("{model_hash}:{name}:{raw_val}:{raw_unit}").as_bytes(),
            ),
            target_dims,
            scale_factor,
            0.0,
            raw_unit,
            MODEL_PACK_TARGET_BASIS,
            None,
            None,
        ));
    }
    for (axis, (raw_lo, raw_hi, raw_unit, scale_factor, target_dims)) in axis_meta {
        for (side, raw_v) in [
            (ValidityBoundSide::Lower, raw_lo),
            (ValidityBoundSide::Upper, raw_hi),
        ] {
            receipts.push(ModelNormalizationReceipt::new(
                ModelNormalizationTarget::ValidityBound {
                    model: model_hash,
                    axis: axis.clone(),
                    side,
                },
                hash_domain(
                    MODEL_LITERAL_DOMAIN,
                    format!("{model_hash}:{axis}:{side:?}:{raw_v}:{raw_unit}").as_bytes(),
                ),
                target_dims,
                scale_factor,
                0.0,
                raw_unit.clone(),
                MODEL_PACK_TARGET_BASIS,
                None,
                None,
            ));
        }
    }
    Ok((card, receipts))
}

fn convert_linear_to_si(value: f64, unit: &str, declared_dims: Dims) -> Result<(f64, f64, Dims)> {
    if let Ok(parsed) = units::parse_unit(unit) {
        let scale = if parsed.is_coherent() {
            1.0
        } else {
            parsed.scale_f64()
        };
        let si_val = if parsed.is_coherent() {
            value
        } else {
            value * scale
        };
        if !si_val.is_finite() {
            return Err(Refusal::new(
                Rule::Overflow,
                format!("{value} {unit:?} overflows f64 in SI"),
                "write the value in a unit nearer its magnitude",
            ));
        }
        Ok((si_val, scale, parsed.dims))
    } else {
        Ok((value, 1.0, declared_dims))
    }
}

/// Write canonical `constitutive-v1` TSV (`manifest.tsv` + `models.tsv`) independent of input model/parameter
/// order, and compile through `fs_matdb::NormalizedModelPack::new` (`FSMODPK`) with full `from_bytes_verified`.
pub fn write_and_compile(spec: &ConstitutivePackSpec) -> Result<CompiledConstitutivePack> {
    lint_spec(spec)?;

    let mut built: Vec<(ContentHash, ConstitutiveModelCard, Vec<ModelNormalizationReceipt>, &ModelCardSpec)> =
        Vec::with_capacity(spec.models.len());
    for m in &spec.models {
        let (card, receipts) = build_card_and_receipts(m)?;
        let h = card.content_hash();
        built.push((h, card, receipts, m));
    }
    // Canonical order by content hash so permuting input models yields identical TSV & compiled bytes.
    built.sort_by_key(|(h, ..)| *h);

    let mut manifest = String::new();
    manifest.push_str("version\t1\n");
    manifest.push_str(&format!("pack_id\t{}\n", spec.header.pack_id));
    manifest.push_str(&format!("citation\t{}\n", spec.header.citation));
    manifest.push_str(&format!("licence\t{}\n", spec.header.licence));
    manifest.push_str(&format!(
        "redistribution_terms\t{}\n",
        spec.header.redistribution_terms
    ));
    manifest.push_str(&format!("source\tconstitutive-v1\t{MODELS_FILE}\tlinear-si\n"));

    let mut models_tsv = String::from("fchem.constitutive-tsv.v1\n");
    let mut cards = Vec::with_capacity(built.len());
    let mut all_receipts = Vec::new();
    for (idx, (_, card, receipts, raw_spec)) in built.into_iter().enumerate() {
        let mid = format!("m{idx}");
        models_tsv.push_str(&format!(
            "model\t{mid}\t{}\t{}\t{}\t{}\t{}\n",
            card.law.0,
            card.law_version,
            card.state_schema_version,
            raw_spec.source_label,
            raw_spec.licence
        ));
        for (pname, pval) in &card.parameters {
            models_tsv.push_str(&format!(
                "param\t{mid}\t{pname}\t{:.17e}\t{}\tlinear\n",
                pval.value,
                dims_to_str(pval.dims)
            ));
        }
        for (aname, &(lower, upper)) in card.validity.bounds() {
            models_tsv.push_str(&format!(
                "axis\t{mid}\t{aname}\t{:.17e}\t{:.17e}\n",
                lower, upper
            ));
        }
        cards.push(card);
        all_receipts.extend(receipts);
    }

    let mut files = BTreeMap::new();
    files.insert(MANIFEST_FILE.to_owned(), manifest.into_bytes());
    files.insert(MODELS_FILE.to_owned(), models_tsv.into_bytes());
    let tsv = TsvFiles { files };

    let pack = NormalizedModelPack::new(
        spec.header.pack_id.clone(),
        MODEL_COMPILER_ID,
        tsv.envelope(),
        spec.header.redistribution_terms.clone(),
        cards,
        all_receipts,
    )
    .map_err(|e| grammar("NormalizedModelPack::new", format!("fs-matdb refused model pack: {e}")))?;

    let bytes = pack.to_bytes();
    let expected = pack.content_hash();
    let decoded = NormalizedModelPack::from_bytes_verified(expected, &bytes).map_err(|e| {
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

    Ok(CompiledConstitutivePack { pack, tsv })
}

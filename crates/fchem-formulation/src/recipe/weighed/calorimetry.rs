//! Parse the sourced branch transfer and reported DSC record for a retained article component.

mod trace;

use super::{bounds, invalid, take_string, ArticleCalorimetry};
use crate::basis::weighed::ArticleDscTransfer;
use crate::recipe::toml::Value;
use crate::{
    CoreDscCard, DscBranch, DscMassBasis, DscScan, FormulationResult, FormulationSpec,
    IngredientRef, LicenseTier, QuantityInput, SpecRevisionRef,
};
use fs_blake3::ContentHash;
use std::collections::BTreeMap;
use super::RestedScan;
use crate::basis::pcm_budget::repeat::{RestProtocol, paired_melt_recovery};

fn branch(value: &str) -> FormulationResult<DscBranch> {
    match value {
        "melting" => Ok(DscBranch::Melting),
        "crystallization" => Ok(DscBranch::Crystallization),
        _ => Err(invalid("transition branch must be melting or crystallization")),
    }
}

pub(super) fn parse_calorimetry(value: Value, spec: &FormulationSpec)
    -> FormulationResult<ArticleCalorimetry>
{
    let Value::Table(mut fields) = value else {
        return Err(invalid("article.latent requires a DSC transfer table"));
    };
    let requested = take_string(&mut fields, "branch")?;
    let transfer = ArticleDscTransfer {
        capsule_slot: take_string(&mut fields, "capsule_slot")?,
        branch: branch(&requested)?,
        core_retention_source: take_string(&mut fields, "core_retention_source")?,
        enthalpy_transfer_source: take_string(&mut fields, "enthalpy_transfer_source")?,
    };
    let Some(Value::Table(dsc)) = fields.remove("dsc") else {
        return Err(invalid("article.latent.dsc requires an independent core DSC record"));
    };
    let repeat = fields.remove("repeat");
    if let Some(key) = fields.keys().next() {
        return Err(invalid(format!("unknown article.latent field {key:?}")));
    }
    let slot = spec.slots().get(&transfer.capsule_slot)
        .ok_or_else(|| invalid("capsule_slot is absent from the weighed recipe"))?;
    let IngredientRef::PcmSubassembly { core, .. } = slot.ingredient() else {
        return Err(invalid("selected ingredient is not a core/shell capsule"));
    };
    let card = read_card(dsc, core)?;
    let repeat = repeat.map(|value| -> FormulationResult<_> {
        let Value::Table(mut pair) = value else {
            return Err(invalid("article.latent.repeat requires a rest protocol and a second scan"));
        };
        let protocol = RestProtocol {
            duration_s: take_string(&mut pair, "duration_s")?.parse()?,
            temperature_k: bounds(pair.remove("temperature_k").as_ref(), "repeat.temperature_k")?,
            matching_source: take_string(&mut pair, "matching_source")?,
            conditioning_source: take_string(&mut pair, "conditioning_source")?,
        };
        let Some(Value::Table(dsc)) = pair.remove("dsc") else {
            return Err(invalid("article.latent.repeat.dsc requires the later core acquisition"));
        };
        if let Some(key) = pair.keys().next() {
            return Err(invalid(format!("unknown article.latent.repeat field {key:?}")));
        }
        let later = read_card(dsc, core)?;
        let recovery = paired_melt_recovery(&card, &later, &protocol)?;
        Ok(RestedScan { card: later, protocol, recovery })
    }).transpose()?;
    Ok(ArticleCalorimetry { transfer, card, repeat })
}

fn read_card(mut dsc: BTreeMap<String, Value>, core: &IngredientRef) -> FormulationResult<CoreDscCard> {
    let core_id = take_string(&mut dsc, "core_ingredient_id")?;
    if core.id().display() != core_id {
        return Err(invalid("core_ingredient_id on the DSC record differs from the retained capsule core"));
    }
    let basis = match take_string(&mut dsc, "basis")?.as_str() {
        "J/g-core" => DscMassBasis::Core,
        "J/g-capsule" => DscMassBasis::Capsule,
        "J/g-article" => DscMassBasis::FinalArticle,
        _ => return Err(invalid("unknown DSC heat normalization")),
    };
    let reported = dsc.remove("enthalpy");
    let acquisition = dsc.remove("trace");
    let source = take_string(&mut dsc, "source")?;
    let document = take_string(&mut dsc, "document_blake3")?;
    let hash = document.strip_prefix("blake3:")
        .filter(|hex| hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
        .and_then(ContentHash::from_hex)
        .ok_or_else(|| invalid("DSC document_blake3 requires blake3:<64 lowercase hex>"))?;
    let revision = take_string(&mut dsc, "revision")?;
    let tier_text = take_string(&mut dsc, "tier")?;
    let tier = LicenseTier::from_display_name(&tier_text).ok_or_else(|| invalid("unknown DSC record tier"))?;
    let scan_branch = take_string(&mut dsc, "branch")?;
    let scan = DscScan {
        branch: branch(&scan_branch)?,
        scan_rate_k_per_min: take_string(&mut dsc, "scan_rate_k_per_min")?.parse()?,
        cycle_index: take_string(&mut dsc, "cycle_index")?.parse()
            .map_err(|_| invalid("DSC cycle_index requires an unsigned integer within u32"))?,
        thermal_history: take_string(&mut dsc, "thermal_history")?,
    };
    if let Some(key) = dsc.keys().next() {
        return Err(invalid(format!("unknown article.latent.dsc field {key:?}")));
    }
    let record = SpecRevisionRef::new(hash, &revision, tier)?;
    let core = core.clone();
    let card = match (reported, acquisition) {
        (Some(value), None) => {
            let heat = bounds(Some(&value), "article.latent.dsc.enthalpy")?;
            CoreDscCard::new(core, record, QuantityInput::measured(heat, &source)?, basis, scan)?
        }
        (None, Some(value)) => CoreDscCard::from_trace(core, record, &source, basis, scan, trace::parse(value)?)?,
        _ => return Err(invalid("supply exactly one DSC source: a reported enthalpy or a trace acquisition")),
    };
    Ok(card)
}

//! Parse the sourced branch transfer and reported DSC record for a retained article component.

use super::{bounds, invalid, quantity, string, take_string};
use fchem_formulation::basis::weighed::{ArticleDscTransfer, WeighedArticle};
use fchem_formulation::recipe::toml::Value;
use fchem_formulation::{
    CoreDscCard, DscBranch, DscMassBasis, DscScan, FormulationResult, FormulationSpec,
    IngredientRef, LicenseTier, QuantityInput, SpecRevisionRef,
};
use fs_blake3::ContentHash;

fn branch(value: &str) -> FormulationResult<DscBranch> {
    match value {
        "melting" => Ok(DscBranch::Melting),
        "crystallization" => Ok(DscBranch::Crystallization),
        _ => Err(invalid("transition branch must be melting or crystallization")),
    }
}

pub(super) fn render(value: Value, spec: &FormulationSpec, article: &WeighedArticle<'_>)
    -> FormulationResult<String>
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
    let Some(Value::Table(mut dsc)) = fields.remove("dsc") else {
        return Err(invalid("article.latent.dsc requires an independent core DSC record"));
    };
    if let Some(key) = fields.keys().next() {
        return Err(invalid(format!("unknown article.latent field {key:?}")));
    }
    let core_id = take_string(&mut dsc, "core_ingredient_id")?;
    let slot = spec.slots().get(&transfer.capsule_slot)
        .ok_or_else(|| invalid("capsule_slot is absent from the weighed recipe"))?;
    let IngredientRef::PcmSubassembly { core, core_mass_fraction, .. } = slot.ingredient() else {
        return Err(invalid("selected ingredient is not a core/shell capsule"));
    };
    if core.id().display() != core_id {
        return Err(invalid("core_ingredient_id on the DSC record differs from the retained capsule core"));
    }
    let basis = match take_string(&mut dsc, "basis")?.as_str() {
        "J/g-core" => DscMassBasis::Core,
        "J/g-capsule" => DscMassBasis::Capsule,
        "J/g-article" => DscMassBasis::FinalArticle,
        _ => return Err(invalid("unknown DSC heat normalization")),
    };
    let enthalpy = bounds(dsc.remove("enthalpy").as_ref(), "article.latent.dsc.enthalpy")?;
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
    let card = CoreDscCard::new(core.as_ref().clone(), SpecRevisionRef::new(hash, &revision, tier)?,
        QuantityInput::measured(enthalpy, &source)?, basis, scan)?;
    let capacity = article.intact_core_capacity(spec, &transfer, &card)?;
    Ok(format!(
        concat!(
            r#","latent_capacity":{{"status":"Estimated","authority":"unadmitted","grants":[],"#,
            r#""observable":"full-transition heat magnitude of retained capsule slot","capsule_slot":{},"#,
            r#""core_ingredient_id":{},"branch":{},"core_retention_source":{},"enthalpy_transfer_source":{},"#,
            r#""core_mass_fraction_in_capsule":{},"dsc":{{"basis":"J/g-core","source":{},"enthalpy":{},"#,
            r#""document_blake3":{},"revision":{},"tier":{},"branch":{},"scan_rate_k_per_min":"{}","cycle_index":{},"thermal_history":{}}},"#,
            r#""retained_core_mass":{},"core_fraction_in_article":{},"total":{},"per_finished_mass":{}}}"#
        ),
        string(&transfer.capsule_slot), string(&core_id), string(&requested),
        string(&transfer.core_retention_source), string(&transfer.enthalpy_transfer_source),
        quantity(*core_mass_fraction, "1"), string(&source), quantity(enthalpy, "J/g-core"),
        string(&document), string(&revision), string(&tier_text), string(&scan_branch),
        card.scan().scan_rate_k_per_min, card.scan().cycle_index, string(&card.scan().thermal_history),
        quantity(capacity.core_mass_g, "g"), quantity(capacity.core_fraction, "1"),
        quantity(capacity.total_j, "J/article"), quantity(capacity.per_finished_g_j, "J/g-finished-article"),
    ))
}

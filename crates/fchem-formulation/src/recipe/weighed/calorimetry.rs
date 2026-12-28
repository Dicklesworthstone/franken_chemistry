//! Parse the sourced branch transfer and reported DSC record for a retained article component.

mod trace;

use super::{ArticleCalorimetry, bounds, invalid, no_extra, slip, take_string, typed};
use crate::basis::weighed::ArticleDscTransfer;
use crate::recipe::toml::Value;
use crate::{
    CoreDscCard, DscBranch, DscMassBasis, DscScan, FormulationResult, FormulationSpec,
    IngredientRef, LicenseTier, QuantityInput, Rational, RationalInterval, SpecRevisionRef,
};
use fs_blake3::ContentHash;
use std::collections::BTreeMap;
use super::RestedScan;
use crate::basis::pcm_budget::repeat::{RestProtocol, paired_melt_recovery};
use crate::route::LOWEST_SETPOINT_K;

/// No core stores this much heat in one transition: ice melts at 334 J/g. A higher value has a unit slip in the heat, the
/// sample mass or the heat flow.
const HIGHEST_CORE_J_PER_G: i128 = 3000;

fn require_core_heat(
    heat: RationalInterval,
    reported: Option<&Value>,
    scan: &str,
) -> FormulationResult<()> {
    if heat.hi() <= Rational::integer(HIGHEST_CORE_J_PER_G) {
        return Ok(());
    }
    let what = match reported {
        Some(value) => format!("the core enthalpy {} J/g-core", typed(Some(value))),
        None => format!("the core enthalpy from the {scan} DSC trace"),
    };
    Err(slip(
        format!("{what} is above {HIGHEST_CORE_J_PER_G} J/g-core"),
        "Check the units: 200000 J/kg is 200 J/g-core, the sample mass is in mg and the heat flow in mW.",
    ))
}

/// The specimen temperature of the rest. A range that reaches 0 K is left to the check of the rest protocol.
fn rest_temperature(value: Option<&Value>) -> FormulationResult<RationalInterval> {
    let range = bounds(value, "repeat.temperature_k")?;
    if range.lo() > Rational::ZERO && range.lo() < Rational::integer(LOWEST_SETPOINT_K) {
        return Err(slip(
            format!("repeat.temperature_k {} is below {LOWEST_SETPOINT_K} K", typed(value)),
            "Give the rest temperature in kelvin: 20 °C is 293.15 K.",
        ));
    }
    Ok(range)
}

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
    no_extra(&fields, "article.latent")?;
    let slot = spec.slots().get(&transfer.capsule_slot)
        .ok_or_else(|| invalid("capsule_slot is absent from the weighed recipe"))?;
    let IngredientRef::PcmSubassembly { core, .. } = slot.ingredient() else {
        return Err(invalid("selected ingredient is not a core/shell capsule"));
    };
    let card = read_card(dsc, core, "first")?;
    let repeat = repeat
        .map(|value| -> FormulationResult<_> {
            let Value::Table(mut pair) = value else {
                return Err(invalid("article.latent.repeat requires a rest protocol and a second scan"));
            };
            let protocol = RestProtocol {
                duration_s: take_string(&mut pair, "duration_s")?.parse()?,
                temperature_k: rest_temperature(pair.remove("temperature_k").as_ref())?,
                matching_source: take_string(&mut pair, "matching_source")?,
                conditioning_source: take_string(&mut pair, "conditioning_source")?,
            };
            let Some(Value::Table(dsc)) = pair.remove("dsc") else {
                return Err(invalid("article.latent.repeat.dsc requires the later core acquisition"));
            };
            no_extra(&pair, "article.latent.repeat")?;
            let later = read_card(dsc, core, "repeat")?;
            let recovery = paired_melt_recovery(&card, &later, &protocol)?;
            Ok(RestedScan { card: later, protocol, recovery })
        })
        .transpose()?;
    Ok(ArticleCalorimetry { transfer, card, repeat })
}

fn read_card(
    mut dsc: BTreeMap<String, Value>,
    core: &IngredientRef,
    scan_name: &str,
) -> FormulationResult<CoreDscCard> {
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
    no_extra(&dsc, "article.latent.dsc")?;
    let record = SpecRevisionRef::new(hash, &revision, tier)?;
    let core = core.clone();
    let card = match (reported, acquisition) {
        (Some(value), None) => {
            let heat = bounds(Some(&value), "article.latent.dsc.enthalpy")?;
            require_core_heat(heat, Some(&value), scan_name)?;
            CoreDscCard::new(core, record, QuantityInput::measured(heat, &source)?, basis, scan)?
        }
        (None, Some(value)) => {
            let card = CoreDscCard::from_trace(core, record, &source, basis, scan, trace::parse(value)?)?;
            require_core_heat(card.enthalpy_j_per_g_core().bounds(), None, scan_name)?;
            card
        }
        _ => return Err(invalid("supply exactly one DSC source: a reported enthalpy or a trace acquisition")),
    };
    Ok(card)
}

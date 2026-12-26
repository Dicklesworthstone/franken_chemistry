//! Optional calorimetry input to the foam command.

use super::bound_pu::design::{
    ingredient_json, invalid, pcm_component, spec_revision, string, take, tier, whole,
};
use super::bound_pu::pu::quantity;
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::QuantityInput;
use fchem_formulation::basis::foam::FoamGasSupport;
use fchem_formulation::basis::pcm_budget::{
    CoreDscCard, DscBranch, DscMassBasis, DscScan, PcmLatentBudget,
};
use fchem_rung_network::digits;

/// Input limit for a measured core transition enthalpy. It catches common J/kg entries
/// without inferring a unit or converting the input.
const MAX_ENTHALPY_J_PER_G: i128 = 3_000;

pub(super) const FLAG: &str = "--core-dsc BASIS ENTHALPY_LOW ENTHALPY_HIGH SOURCE REVISION DOC_BLAKE3 TIER melting|crystallization SCAN_K_PER_MIN CYCLE THERMAL_HISTORY CORE_COMPONENT (measured enthalpy magnitudes, J/g-core; ordered core identity checked against recipe)";

pub(super) fn parse(arguments: &[String], cursor: &mut usize) -> Result<CoreDscCard> {
    parse_for_flag("--core-dsc", arguments, cursor)
}

pub(super) fn parse_for_flag(
    flag: &str,
    arguments: &[String],
    cursor: &mut usize,
) -> Result<CoreDscCard> {
    let f = take(arguments, cursor, 11, flag)?;
    let basis = match f[0].as_str() {
        "J/g-core" => DscMassBasis::Core,
        "J/g-capsule" => DscMassBasis::Capsule,
        "J/g-article" => DscMassBasis::FinalArticle,
        _ => {
            return Err(invalid(
                "unknown DSC mass basis; use J/g-core for the core card",
            ));
        }
    };
    let bounds = RationalInterval::new(f[1].parse()?, f[2].parse()?)?;
    if bounds.hi() > Rational::integer(MAX_ENTHALPY_J_PER_G) {
        let lo = digits(bounds.lo());
        let hi = digits(bounds.hi());
        let thousand = Rational::integer(1000);
        let advice = match (
            bounds.lo() > Rational::integer(MAX_ENTHALPY_J_PER_G) && bounds.lo() != bounds.hi(),
            bounds.lo().checked_div(thousand).ok(),
            bounds.hi().checked_div(thousand).ok(),
        ) {
            (true, Some(lo_g), Some(hi_g)) => format!(
                "Give the enthalpy per gram of core. J/kg divided by 1000 is J/g; {lo} J/kg is {} J/g and {hi} J/kg is {} J/g.",
                digits(lo_g),
                digits(hi_g),
            ),
            (_, _, Some(hi_g)) => format!(
                "Give the enthalpy per gram of core. J/kg divided by 1000 is J/g; {hi} J/kg is {} J/g.",
                digits(hi_g),
            ),
            _ => "Give the enthalpy per gram of core. J/kg divided by 1000 is J/g.".into(),
        };
        return Err(Refusal::new(
            RefusalCode::NetworkDomain,
            format!(
                "{flag}: enthalpy [{lo}, {hi}] {} exceeds the {MAX_ENTHALPY_J_PER_G} J/g-core input limit",
                f[0],
            ),
            advice,
        ));
    }
    let enthalpy = QuantityInput::measured(bounds, &f[3])?;
    let record = spec_revision(&f[5], &f[4], tier(&f[6])?)?;
    let branch = match f[7].as_str() {
        "melting" => DscBranch::Melting,
        "crystallization" => DscBranch::Crystallization,
        _ => return Err(invalid("DSC branch must be melting or crystallization")),
    };
    let scan = DscScan {
        branch,
        scan_rate_k_per_min: f[8].parse()?,
        cycle_index: whole(&f[9], &format!("the cycle of {flag}"))?,
        thermal_history: f[10].clone(),
    };
    let core = pcm_component(arguments, cursor)?;
    CoreDscCard::new(core, record, enthalpy, basis, scan)
}

pub(super) fn output(
    gas: &FoamGasSupport,
    slot: Option<&str>,
    card: CoreDscCard,
    point: Option<(Rational, Rational, Rational)>,
    joint: Option<&super::joint::Options>,
) -> Result<String> {
    let slot = slot
        .ok_or_else(|| invalid("a core DSC card requires an identified capsule in the recipe"))?;
    let budget = PcmLatentBudget::from_foam(gas, slot, card)?;
    let card = budget.card();
    let enclosure = budget.enclosure()?;
    let joint = match joint {
        Some(options) => super::joint::output(&budget, options)?,
        None => "null".into(),
    };
    let branch = match card.scan().branch {
        DscBranch::Melting => "melting",
        DscBranch::Crystallization => "crystallization",
    };
    let point = match point {
        Some((escaped, core_share, enthalpy)) => {
            let v = budget.evaluate(escaped, core_share, enthalpy)?;
            format!(
                r#"{{"escaped_co2_g":"{escaped}","core_share":"{core_share}","enthalpy_j_per_g_core":"{enthalpy}","total_batch_j":"{}","j_per_g_final_article":"{}"}}"#,
                v.total_batch_j, v.per_final_g_j
            )
        }
        None => "null".into(),
    };
    Ok(format!(
        concat!(
            r#"{{"observable":"full-transition latent energy magnitude","authority":"unadmitted","#,
            r#""assumptions":["intact retained core","fixed constituent masses","no mixing enthalpy","full transition","DSC interval spans the same support at every composition"],"#,
            r#""core":{},"card":{{"document_blake3":{},"revision":{},"declared_tier":{},"source":{},"enthalpy":{},"branch":"{}","scan_rate_k_per_min":"{}","cycle":{},"thermal_history":{}}},"#,
            r#""total_batch":{},"per_final_mass":{},"point":{},"joint_segment":{}}}"#
        ),
        ingredient_json(card.core())?,
        string(&card.record().doc_hash().to_hex()),
        string(card.record().revision()),
        string(card.record().tier().display_name()),
        string(card.enthalpy_j_per_g_core().source()),
        quantity(card.enthalpy_j_per_g_core().bounds(), "J/g-core"),
        branch,
        card.scan().scan_rate_k_per_min,
        card.scan().cycle_index,
        string(&card.scan().thermal_history),
        quantity(enclosure.total_batch_j, "J"),
        quantity(enclosure.per_final_g_j, "J/g-final-article"),
        point,
        joint
    ))
}

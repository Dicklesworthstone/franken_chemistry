//! Report the core scan and its contribution to the whole finished article.
use super::{quantity, string};
use fchem_formulation::basis::weighed::WeighedArticle;
use fchem_formulation::recipe::weighed::ArticleCalorimetry;
use fchem_formulation::{DscBranch, FormulationResult, FormulationSpec};

fn branch_name(branch: DscBranch) -> &'static str {
    match branch {
        DscBranch::Melting => "melting",
        DscBranch::Crystallization => "crystallization",
    }
}

pub(super) fn render(input: &ArticleCalorimetry, spec: &FormulationSpec, article: &WeighedArticle<'_>)
    -> FormulationResult<String>
{
    let ArticleCalorimetry { transfer, card } = input;
    let capacity = article.intact_core_capacity(spec, transfer, card)?;
    let ingredient = spec.slots()[&transfer.capsule_slot].ingredient();
    let fchem_formulation::IngredientRef::PcmSubassembly { core_mass_fraction, .. } = ingredient else {
        unreachable!("intact_core_capacity checked the capsule identity")
    };
    let core_id = card.core().id().display();
    let source = card.enthalpy_j_per_g_core().source();
    let enthalpy = card.enthalpy_j_per_g_core().bounds();
    let document = format!("blake3:{}", card.record().doc_hash().to_hex());
    let revision = card.record().revision();
    let tier_text = card.record().tier().display_name();
    let scan_branch = branch_name(card.scan().branch);
    let requested = branch_name(transfer.branch);
    Ok(format!(
        concat!(
            r#","latent_capacity":{{"status":"Estimated","authority":"unadmitted","grants":[],"#,
            r#""observable":"full-transition heat magnitude of retained capsule slot","capsule_slot":{},"#,
            r#""core_ingredient_id":{},"branch":{},"core_retention_source":{},"enthalpy_transfer_source":{},"#,
            r#""core_mass_fraction_in_capsule":{},"dsc":{{"basis":"J/g-core","source":{},"enthalpy":{},"#,
            r#""document_blake3":{},"revision":{},"tier":{},"branch":{},"scan_rate_k_per_min":"{}","cycle_index":{},"thermal_history":{}}},"#,
            r#""retained_core_mass":{},"core_fraction_in_article":{},"total":{},"per_finished_mass":{}}}"#
        ),
        string(&transfer.capsule_slot), string(&core_id), string(requested),
        string(&transfer.core_retention_source), string(&transfer.enthalpy_transfer_source),
        quantity(*core_mass_fraction, "1"), string(source), quantity(enthalpy, "J/g-core"),
        string(&document), string(revision), string(tier_text), string(scan_branch),
        card.scan().scan_rate_k_per_min, card.scan().cycle_index, string(&card.scan().thermal_history),
        quantity(capacity.core_mass_g, "g"), quantity(capacity.core_fraction, "1"),
        quantity(capacity.total_j, "J/article"), quantity(capacity.per_finished_g_j, "J/g-finished-article"),
    ))
}

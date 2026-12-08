//! Evaluate recharge from a recipe and its final whole-article weighing.
use std::fs::File;
use std::io::Read;

use super::bound_pu::design::{formulation_error, invalid, string};
use super::bound_pu::pu::quantity;
use super::{input, report};
use super::json::{interval_json, sourced_json};
use fchem_elements::Result;
use fchem_formulation::{RationalInterval, RecipeDecl};
use fchem_formulation::recipe::toml::MAX_DOCUMENT_BYTES;
use fchem_formulation::recipe::weighed::WeighedLatentInput;
use fchem_rung_meso::pcm_inventory::PopulationMaterialBinding;
use fchem_rung_meso::pcm_inventory::weighed::WeighedHistoryRecharge;

fn document(path: &str, stdin: &mut impl Read) -> Result<String> {
    let mut file;
    let reader: &mut dyn Read = if path == "-" {
        stdin
    } else {
        file = File::open(path).map_err(|e| invalid(format!("cannot open {path:?}: {e}")))?;
        &mut file
    };
    let mut bytes = Vec::new();
    reader.take((MAX_DOCUMENT_BYTES + 1) as u64).read_to_end(&mut bytes)
        .map_err(|e| invalid(format!("cannot read {path:?}: {e}")))?;
    if bytes.len() > MAX_DOCUMENT_BYTES {
        return Err(invalid(format!("input {path:?} exceeds {MAX_DOCUMENT_BYTES} bytes")));
    }
    String::from_utf8(bytes).map_err(|e| invalid(format!("input {path:?} is not UTF-8: {e}")))
}

pub(super) fn run(
    parsed: input::Parsed<'_>, recipe: &str, record: &str, stdin: &mut impl Read,
) -> Result<String> {
    if recipe == "-" && record == "-" {
        return Err(invalid("only one of the recipe and weighing record may use standard input"));
    }
    let recipe_bytes = document(recipe, stdin)?;
    let record_bytes = document(record, stdin)?;
    let declared = RecipeDecl::from_toml(&recipe_bytes).map_err(formulation_error)?;
    let data = WeighedLatentInput::from_toml(&declared, &record_bytes).map_err(formulation_error)?;
    let article = data.feed.finish_article(data.article.clone()).map_err(formulation_error)?;
    let binding = PopulationMaterialBinding {
        expected_formulation: data.compiled.id(),
        capsule_slot: parsed.binding.capsule_slot,
        expected_capsule: parsed.binding.expected_capsule,
        reference_dsc: data.card.record().clone(),
        reference_scan: data.card.scan().clone(),
        recharge_cycle_index: parsed.binding.cycle,
        specimen_state: parsed.binding.specimen_state,
        transfer_assumption: parsed.binding.transfer_assumption,
    };
    let run = WeighedHistoryRecharge::from_article(
        &data.compiled, &article, &data.transfer, &data.card,
        &parsed.population, binding, &parsed.segments,
    ).map_err(formulation_error)?;
    let (population, stages) = report::history_json(
        run.recharge(), run.capacities(), run.full_capacity().total_j, &parsed.growth_declarations,
    )?;
    let feed = data.feed.record();
    let binding = run.binding();
    let full = run.full_capacity();
    let readings = feed.indicated_g.iter().map(|(name, bounds)| {
        format!("{}:{}", string(name), quantity(*bounds, "g"))
    }).collect::<Vec<_>>();
    let retained = data.article.retained_slots.iter().map(|(name, source)| {
        format!("{}:{}", string(name), string(source))
    }).collect::<Vec<_>>();
    let last = run.recharge().final_trace();
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.weighed-article-recharge.v1","ok":true,"model_status":"Estimated","authority":"unadmitted","admitted":false,"grants":[],"physical_recharge_claim":"Indeterminate","#,
            r#""origin":{},"recipe_blake3":{},"weighing_record_blake3":{},"formulation_id":{},"#,
            r#""weighing":{{"feed_source":{},"programmed_total":{},"indicated_slots":{{{}}},"calibration_source":{},"scale":{},"offset":{},"article_checkpoint":{},"article_indicated":{},"corrected_article_mass":{},"retained_slots":{{{}}}}},"#,
            r#""inventory":{{"basis":"whole-finished-article","capsule_slot":{},"capsule_id":{},"core_id":{},"core_retention_source":{},"enthalpy_transfer_source":{},"retained_core_mass":{},"core_fraction_in_article":{},"full_melting_capacity":{},"full_melting_capacity_per_final_mass":{}}},"#,
            r#""melting_dsc":{{"enthalpy":{},"document_blake3":{},"revision":{},"tier":{},"scan_rate_k_per_min":{},"cycle_index":{},"thermal_history":{}}},"#,
            r#""population_binding":{{"recharge_cycle":{},"specimen_state":{},"transfer_assumption":{}}},"thermal_reduction":{},"population":[{}],"stages":[{}],"#,
            r#""final":{{"elapsed_s":{},"recovered_latent_fraction":{},"uncrystallized_latent_fraction":{},"never_nucleated_latent_fraction":{},"next_melt_capacity":{}}},"#,
            r#""capsule_integrity":"unidentified","retention_is_a_sourced_assumption":true,"source_documents_verified":false}}"#,
        ),
        string(&data.origin), string(&fs_blake3::hash_bytes(recipe_bytes.as_bytes()).to_hex()),
        string(&fs_blake3::hash_bytes(record_bytes.as_bytes()).to_hex()), string(&data.compiled.id().display()),
        string(&feed.source), quantity(RationalInterval::point(feed.programmed_total_g), "g"),
        readings.join(","), string(&feed.calibration.source), quantity(feed.calibration.scale, "1"),
        quantity(feed.calibration.offset_g, "g"), string(&data.article.source), quantity(data.article.indicated_g, "g"),
        quantity(run.article_bounds().article_mass_g, "g"), retained.join(","),
        string(&binding.capsule_slot), string(&binding.expected_capsule.display()), string(&data.card.core().id().display()),
        string(&data.transfer.core_retention_source), string(&data.transfer.enthalpy_transfer_source),
        quantity(full.core_mass_g, "g"), quantity(full.core_fraction, "1"),
        quantity(full.total_j, "J"), quantity(full.per_finished_g_j, "J/g-final-article"),
        sourced_json(data.card.enthalpy_j_per_g_core(), "J/g-core"), string(&data.card.record().doc_hash().to_hex()),
        string(data.card.record().revision()), string(data.card.record().tier().display_name()),
        string(&data.card.scan().scan_rate_k_per_min.to_string()), data.card.scan().cycle_index,
        string(&data.card.scan().thermal_history), binding.recharge_cycle_index, string(&binding.specimen_state),
        string(&binding.transfer_assumption), report::thermal_json(run.recharge().population().thermal()), population, stages,
        string(&last.elapsed_s.to_string()), interval_json(last.recovered_fraction, "1"),
        interval_json(last.uncrystallized_fraction, "1"), interval_json(last.never_nucleated_fraction, "1"),
        report::capacity_json(run.final_capacity()),
    ))
}

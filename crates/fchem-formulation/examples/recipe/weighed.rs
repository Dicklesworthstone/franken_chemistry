//! Read a batch record independently of the immutable recipe document.
#[path = "weighed/article.rs"]
mod article;
#[path = "weighed/latent.rs"]
mod latent;

use fchem_formulation::{FormulationResult, RecipeDecl};
use fchem_formulation::recipe::weighed::WeighedBatchInput;
use super::report::{quantity, rational, string};

pub(super) fn report(recipe_text: &str, record_text: &str) -> FormulationResult<String> {
    let declared = RecipeDecl::from_toml(recipe_text)?;
    let WeighedBatchInput { compiled, origin, feed, pu, article } =
        WeighedBatchInput::from_toml(&declared, record_text)?;
    let spec = &compiled;
    let record = feed.record();
    let mut slots = Vec::new();
    for (name, fraction) in feed.fraction_bounds()? {
        slots.push(format!(
            "{{\"slot\":{},\"programmed_g\":{},\"indicated\":{},\"fraction_projection\":{}}}",
            string(&name), rational(feed.programmed_g()[&name]),
            quantity(record.indicated_g[&name], "g"), quantity(fraction, "1"),
        ));
    }
    let article_json = match article {
        Some(input) => {
            let finished = feed.finish_article(input.record)?;
            let latent = input.latent.map(|scan| latent::render(&scan, spec, &finished))
                .transpose()?.unwrap_or_default();
            article::render(&finished, &latent)
        }
        None => String::new(),
    };
    let pu_json = match pu.as_ref() {
        Some(batch) => {
            let achieved = feed.achieved_pu_index(batch.bound())?;
            format!(
                concat!(
                    ",\"pu\":{{\"method\":\"shared-calibration-linear-fractional-extrema\",",
                    "\"convention\":\"PU-CONV-1\",\"programmed_mass_index\":{},",
                    "\"achieved_index\":{},\"active_h_lower_bound_eq\":{},\"residual_gap\":\"0\"}}"
                ),
                quantity(batch.bound().supplied_index(), "index"),
                quantity(achieved.index(), "index"),
                rational(achieved.active_h_lower_bound_eq()),
            )
        }
        None => String::new(),
    };
    Ok(format!(
        concat!(
            "{{\"schema\":\"fchem.weighed-feed.v1\",\"ok\":true,\"admitted\":false,",
            "\"basis\":\"dispensed-feed\",\"origin\":{},\"source\":{},\"formulation_id\":{},",
            "\"recipe_blake3\":{},\"weighing_record_blake3\":{},",
            "\"calibration\":{{\"source\":{},\"scale\":{},\"offset\":{}}},",
            "\"support\":\"one shared scale and offset; box of net indications\",",
            "\"method\":\"exact-monotone-ratio-extrema\",\"residual_gap\":\"0\",",
            "\"corrected_total\":{},\"slots\":[{}]{}{}}}"
        ),
        string(&origin), string(&record.source), string(&record.formulation.display()),
        string(&fs_blake3::hash_bytes(recipe_text.as_bytes()).to_hex()),
        string(&fs_blake3::hash_bytes(record_text.as_bytes()).to_hex()),
        string(&record.calibration.source), quantity(record.calibration.scale, "1"),
        quantity(record.calibration.offset_g, "g"), quantity(feed.total_g(), "g"), slots.join(","), pu_json, article_json,
    ))
}

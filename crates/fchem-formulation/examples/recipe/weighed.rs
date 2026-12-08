//! Read a batch record independently of the immutable recipe document.
#[path = "weighed/article.rs"]
mod article;
#[path = "weighed/latent.rs"]
mod latent;

use std::collections::BTreeMap;

use fchem_formulation::basis::weighed::{BalanceCalibration, WeighedFeed, WeighingRecord};
use fchem_formulation::recipe::RecipePuContext;
use fchem_formulation::recipe::toml::{self, Value};
use fchem_formulation::{
    FormulationCode, FormulationId, FormulationRefusal, FormulationResult, QuantityInput, Rational,
    RationalInterval, RecipeDecl,
};

use super::report::{quantity, rational, string};

fn invalid(reason: impl Into<String>) -> FormulationRefusal {
    FormulationRefusal::new(
        FormulationCode::CompositionEnclosure,
        reason,
        "Use a fchem.weighing.v1 document with the recipe ID, batch and calibration sources, calibration bounds and one net reading per slot.",
    )
}

fn take_string(fields: &mut BTreeMap<String, Value>, name: &str) -> FormulationResult<String> {
    match fields.remove(name) {
        Some(Value::Str(value)) => Ok(value),
        _ => Err(invalid(format!("expected a quoted string for {name}"))),
    }
}

fn endpoint(value: &Value, name: &str) -> FormulationResult<Rational> {
    match value {
        Value::Str(text) => Ok(text.parse()?),
        _ => Err(invalid(format!("expected a quoted exact number for {name}"))),
    }
}

fn bounds(value: Option<&Value>, name: &str) -> FormulationResult<RationalInterval> {
    match value {
        Some(Value::Array(pair)) if pair.len() == 2 => {
            Ok(RationalInterval::new(endpoint(&pair[0], name)?, endpoint(&pair[1], name)?)?)
        }
        Some(value @ Value::Str(_)) => Ok(RationalInterval::point(endpoint(value, name)?)),
        _ => Err(invalid(format!("{name} requires a quoted number or an ordered pair of quoted endpoints"))),
    }
}

/// The weighing record declares additional moisture already included in the
/// as-supplied ingredient masses, plus a rationale for every inactive slot.
fn pu_context(value: Value, total: Rational, origin: &str) -> FormulationResult<RecipePuContext> {
    let Value::Table(mut fields) = value else {
        return Err(invalid("pu must be a table"));
    };
    let moisture = bounds(fields.remove("residual_water_g").as_ref(), "residual_water_g")?;
    let source = take_string(&mut fields, "residual_water_source")?;
    let residual_water_g = if origin == "illustrative" {
        QuantityInput::illustrative(moisture, source)?
    } else {
        QuantityInput::specified(moisture, source)?
    };
    let mut inactive = BTreeMap::new();
    if let Some(exclusions) = fields.remove("inactive") {
        let Value::Table(exclusions) = exclusions else {
            return Err(invalid("pu.inactive requires a table of slot names and rationales"));
        };
        for (slot, rationale) in exclusions {
            let Value::Str(reason) = rationale else {
                return Err(invalid(format!("inactive slot {slot:?} requires a quoted rationale")));
            };
            inactive.insert(slot, reason);
        }
    }
    if let Some(name) = fields.keys().next() {
        return Err(invalid(format!("unknown pu field {name:?}")));
    }
    Ok(RecipePuContext { batch_mass_g: Some(total), residual_water_g, inactive })
}

pub(super) fn report(recipe_text: &str, record_text: &str) -> FormulationResult<String> {
    let declared = RecipeDecl::from_toml(recipe_text)?;
    let mut fields = toml::parse(record_text)?;
    if take_string(&mut fields, "schema")? != "fchem.weighing.v1" {
        return Err(invalid("unsupported weighing schema"));
    }
    let origin = take_string(&mut fields, "origin")?;
    if !matches!(origin.as_str(), "illustrative" | "batch_record") {
        return Err(invalid("origin must be illustrative or batch_record"));
    }
    let formulation = FormulationId::from_display(&take_string(&mut fields, "formulation_id")?)?;
    let source = take_string(&mut fields, "source")?;
    let calibration = BalanceCalibration {
        source: take_string(&mut fields, "calibration_source")?,
        scale: bounds(fields.remove("scale").as_ref(), "scale")?,
        offset_g: bounds(fields.remove("offset_g").as_ref(), "offset_g")?,
    };
    let programmed_total_g = take_string(&mut fields, "programmed_total_g")?.parse()?;
    let article = fields.remove("article").map(article::parse).transpose()?;
    let pu = fields.remove("pu")
        .map(|value| pu_context(value, programmed_total_g, &origin))
        .transpose()?
        .map(|context| declared.bind_pu(&context))
        .transpose()?;
    let Some(Value::Table(readings)) = fields.remove("indicated_g") else {
        return Err(invalid("missing indicated_g table"));
    };
    if let Some(name) = fields.keys().next() {
        return Err(invalid(format!("unknown weighing field {name:?}")));
    }
    let mut indicated_g = BTreeMap::new();
    for (name, value) in readings {
        let range = bounds(Some(&value), &name)?;
        indicated_g.insert(name, range);
    }
    let recipe;
    let spec = if let Some(pu) = &pu {
        &pu.compiled().spec
    } else {
        recipe = declared.compile()?;
        &recipe.spec
    };
    let feed = WeighedFeed::bind(spec, WeighingRecord {
        formulation, source, programmed_total_g, calibration, indicated_g,
    })?;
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
        Some((record, latent_record)) => {
            let finished = feed.finish_article(record)?;
            let latent = latent_record.map(|input| latent::render(input, spec, &finished))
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
        string(&origin), string(&record.source), string(&formulation.display()),
        string(&fs_blake3::hash_bytes(recipe_text.as_bytes()).to_hex()),
        string(&fs_blake3::hash_bytes(record_text.as_bytes()).to_hex()),
        string(&record.calibration.source), quantity(record.calibration.scale, "1"),
        quantity(record.calibration.offset_g, "g"), quantity(feed.total_g(), "g"), slots.join(","), pu_json, article_json,
    ))
}

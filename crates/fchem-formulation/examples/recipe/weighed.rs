//! Read a batch record independently of the immutable recipe document.
use std::collections::BTreeMap;

use fchem_formulation::basis::weighed::{BalanceCalibration, WeighedFeed, WeighingRecord};
use fchem_formulation::recipe::toml::{self, Value};
use fchem_formulation::{
    FormulationCode, FormulationId, FormulationRefusal, FormulationResult, Rational,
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

pub(super) fn report(recipe_text: &str, record_text: &str) -> FormulationResult<String> {
    let recipe = RecipeDecl::from_toml(recipe_text)?.compile()?;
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
    let feed = WeighedFeed::bind(&recipe.spec, WeighingRecord {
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
    Ok(format!(
        concat!(
            "{{\"schema\":\"fchem.weighed-feed.v1\",\"ok\":true,\"admitted\":false,",
            "\"basis\":\"dispensed-feed\",\"origin\":{},\"source\":{},\"formulation_id\":{},",
            "\"recipe_blake3\":{},\"weighing_record_blake3\":{},",
            "\"calibration\":{{\"source\":{},\"scale\":{},\"offset\":{}}},",
            "\"support\":\"one shared scale and offset; box of net indications\",",
            "\"method\":\"exact-monotone-ratio-extrema\",\"residual_gap\":\"0\",",
            "\"corrected_total\":{},\"slots\":[{}]}}"
        ),
        string(&origin), string(&record.source), string(&formulation.display()),
        string(&fs_blake3::hash_bytes(recipe_text.as_bytes()).to_hex()),
        string(&fs_blake3::hash_bytes(record_text.as_bytes()).to_hex()),
        string(&record.calibration.source), quantity(record.calibration.scale, "1"),
        quantity(record.calibration.offset_g, "g"), quantity(feed.total_g(), "g"), slots.join(","),
    ))
}

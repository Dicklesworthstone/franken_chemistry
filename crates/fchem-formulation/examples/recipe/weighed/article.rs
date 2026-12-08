//! The optional whole-article weighing in a batch record.
use std::collections::BTreeMap;

use fchem_formulation::FormulationResult;
use fchem_formulation::basis::weighed::{ArticleRecord, WeighedArticle};
use fchem_formulation::recipe::toml::Value;

use super::{bounds, invalid, quantity, string, take_string};

pub(super) fn parse(value: Value) -> FormulationResult<(ArticleRecord, Option<Value>)> {
    let Value::Table(mut fields) = value else {
        return Err(invalid("article requires a whole-article weighing table"));
    };
    let feed_source = take_string(&mut fields, "feed_source")?;
    let calibration_source = take_string(&mut fields, "calibration_source")?;
    let source = take_string(&mut fields, "source")?;
    let indicated_g = bounds(fields.remove("indicated_g").as_ref(), "article.indicated_g")?;
    let mut retained_slots = BTreeMap::new();
    if let Some(value) = fields.remove("retained") {
        let Value::Table(sources) = value else {
            return Err(invalid("article.retained requires a table of retained slots and sources"));
        };
        for (name, source) in sources {
            let Value::Str(source) = source else {
                return Err(invalid(format!("retention of {name:?} requires a quoted source")));
            };
            retained_slots.insert(name, source);
        }
    }
    let latent = fields.remove("latent");
    if let Some(name) = fields.keys().next() {
        return Err(invalid(format!("unknown article field {name:?}")));
    }
    Ok((ArticleRecord { feed_source, calibration_source, source, indicated_g, retained_slots }, latent))
}

pub(super) fn render(article: &WeighedArticle<'_>, latent: &str) -> String {
    let record = article.record();
    let bounds = article.bounds();
    let retained = bounds.retained_fractions.iter().map(|(name, fraction)| {
        format!(
            "{{\"slot\":{},\"retention_source\":{},\"fraction_projection\":{}}}",
            string(name), string(&record.retained_slots[name]), quantity(*fraction, "1"),
        )
    }).collect::<Vec<_>>().join(",");
    format!(
        concat!(
            ",\"article\":{{\"basis\":\"whole-finished-article\",\"admitted\":false,",
            "\"method\":\"shared-calibration-loss-and-retention-extrema\",\"residual_gap\":\"0\",",
            "\"source\":{},\"feed_source\":{},\"calibration_source\":{},\"indicated\":{},",
            "\"corrected_mass\":{},\"unassigned_net_loss\":{},\"retained\":[{}],",
            "\"remainder_fraction_projection\":{}{}}}"
        ),
        string(&record.source), string(&record.feed_source), string(&record.calibration_source),
        quantity(record.indicated_g, "g"), quantity(bounds.article_mass_g, "g"),
        quantity(bounds.net_loss_g, "g"), retained, quantity(bounds.remainder_fraction, "1"), latent,
    )
}

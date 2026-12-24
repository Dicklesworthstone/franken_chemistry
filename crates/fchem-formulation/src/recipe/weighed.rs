//! Strict batch record shared by the recipe report and downstream material calculations.

mod calorimetry;

use std::collections::BTreeMap;

use crate::basis::weighed::{
    BalanceCalibration, RetainedFraction, WeighedArticle, WeighedFeed, WeighingRecord,
};
use crate::recipe::RecipePuContext;
use crate::recipe::toml::{self, Value};
use crate::{
    FormulationCode, FormulationId, FormulationRefusal, FormulationResult, QuantityInput, Rational,
    RationalInterval, RecipeDecl,
};

use self::calorimetry::parse_calorimetry;
use super::BoundRecipePu;
use crate::basis::pcm_budget::repeat::{PairedMeltRecovery, RestProtocol};
use crate::basis::weighed::{ArticleDscTransfer, ArticleRecord};
use crate::{CoreDscCard, FormulationSpec};

/// Identified core scan and its declared transfer to the retained capsule population.
#[derive(Debug, Clone)]
pub struct ArticleCalorimetry {
    pub transfer: ArticleDscTransfer,
    pub card: CoreDscCard,
    pub repeat: Option<RestedScan>,
}

/// A later heating cycle on the same core aliquot after a declared rest.
#[derive(Debug, Clone)]
pub struct RestedScan {
    pub card: CoreDscCard,
    pub protocol: RestProtocol,
    pub recovery: PairedMeltRecovery,
}

#[derive(Debug, Clone)]
pub struct FinishedArticleInput {
    pub record: ArticleRecord,
    /// Exact, sourced conditional fractions; distinct from complete retention.
    pub partial_retention: BTreeMap<String, RetainedFraction>,
    pub latent: Option<ArticleCalorimetry>,
}

impl FinishedArticleInput {
    pub fn bind<'a>(&self, feed: &'a WeighedFeed) -> FormulationResult<WeighedArticle<'a>> {
        feed.finish_article_with_partial_retention(
            self.record.clone(),
            self.partial_retention.clone(),
        )
    }
}

/// The immutable recipe command, measured feed, and optional PU and article records.
#[derive(Debug, Clone)]
pub struct WeighedBatchInput {
    pub compiled: FormulationSpec,
    pub origin: String,
    pub feed: WeighedFeed,
    pub pu: Option<BoundRecipePu>,
    pub article: Option<FinishedArticleInput>,
}

/// Complete inputs for using a finished article's retained core inventory downstream.
#[derive(Debug, Clone)]
pub struct WeighedLatentInput {
    pub compiled: FormulationSpec,
    pub origin: String,
    pub feed: WeighedFeed,
    /// Keep the original command and assays for joint weighing selections (§31.8).
    pub pu: Option<BoundRecipePu>,
    pub article: ArticleRecord,
    pub partial_retention: BTreeMap<String, RetainedFraction>,
    pub transfer: ArticleDscTransfer,
    pub card: CoreDscCard,
    /// An observed rest protocol on the core aliquot. It does not set the
    /// article's crystallized fraction or multiply its latent inventory.
    pub repeat: Option<RestedScan>,
}

fn invalid(reason: impl Into<String>) -> FormulationRefusal {
    FormulationRefusal::new(
        FormulationCode::CompositionEnclosure,
        reason,
        "Use a fchem.weighing.v1 document with the recipe ID, batch and calibration sources, calibration bounds and one net reading per slot.",
    )
}

fn no_extra(fields: &BTreeMap<String, Value>, table: &str) -> FormulationResult<()> {
    if let Some(key) = fields.keys().next() {
        return Err(invalid(format!("unknown {table} field {key:?}")));
    }
    Ok(())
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
        _ => Err(invalid(format!(
            "expected a quoted exact number for {name}"
        ))),
    }
}

fn bounds(value: Option<&Value>, name: &str) -> FormulationResult<RationalInterval> {
    match value {
        Some(Value::Array(pair)) if pair.len() == 2 => Ok(RationalInterval::new(
            endpoint(&pair[0], name)?,
            endpoint(&pair[1], name)?,
        )?),
        Some(value @ Value::Str(_)) => Ok(RationalInterval::point(endpoint(value, name)?)),
        _ => Err(invalid(format!(
            "{name} requires a quoted number or an ordered pair of quoted endpoints"
        ))),
    }
}

/// A value that was most likely written in another unit, with the unit it belongs in. Readings show as they were typed.
fn slip(reason: String, repair: &str) -> FormulationRefusal {
    FormulationRefusal::new(FormulationCode::CompositionEnclosure, reason, repair)
}

/// The quoted number or pair of a field, as written in the record.
fn typed(value: Option<&Value>) -> String {
    match value {
        Some(Value::Str(text)) => text.clone(),
        Some(Value::Array(pair)) => pair
            .iter()
            .map(|end| typed(Some(end)))
            .collect::<Vec<_>>()
            .join(" to "),
        _ => String::new(),
    }
}

/// A calibration factor. It is near one, so 100 or 99 to 101 is a percentage, and it would multiply every mass or heat.
/// A range that reaches zero is left to the check of the calibration itself.
fn multiplier(value: Option<&Value>, name: &str) -> FormulationResult<RationalInterval> {
    let range = bounds(value, name)?;
    let half = Rational::new(1, 2)?;
    if range.lo() > Rational::ZERO && (range.lo() < half || range.hi() > Rational::integer(2)) {
        return Err(slip(
            format!("{name} {} is outside 0.5 to 2", typed(value)),
            "Give it as a multiplier: 100% is 1, and 99% to 101% is 0.99 to 1.01.",
        ));
    }
    Ok(range)
}

fn slot_evidence(value: Option<Value>, name: &str) -> FormulationResult<BTreeMap<String, String>> {
    let entries = match value {
        None => return Ok(BTreeMap::new()),
        Some(Value::Table(entries)) => entries,
        _ => return Err(invalid(format!("{name} needs a slot table"))),
    };
    entries
        .into_iter()
        .map(|(slot, value)| match value {
            Value::Str(source) => Ok((slot, source)),
            _ => Err(invalid(format!("quote the source for {name}.{slot}"))),
        })
        .collect()
}

/// The weighing record declares additional moisture already included in the
/// as-supplied ingredient masses, plus a rationale for every inactive slot.
fn pu_context(value: Value, total: Rational, origin: &str) -> FormulationResult<RecipePuContext> {
    let Value::Table(mut fields) = value else {
        return Err(invalid("pu must be a table"));
    };
    let moisture = bounds(
        fields.remove("residual_water_g").as_ref(),
        "residual_water_g",
    )?;
    let source = take_string(&mut fields, "residual_water_source")?;
    let residual_water_g = if origin == "illustrative" {
        QuantityInput::illustrative(moisture, source)?
    } else {
        QuantityInput::specified(moisture, source)?
    };
    let inactive = slot_evidence(fields.remove("inactive"), "pu.inactive")?;
    no_extra(&fields, "pu")?;
    Ok(RecipePuContext {
        batch_mass_g: Some(total),
        residual_water_g,
        inactive,
    })
}

fn parse_article(
    value: Value,
) -> FormulationResult<(
    ArticleRecord,
    BTreeMap<String, RetainedFraction>,
    Option<Value>,
)> {
    let Value::Table(mut fields) = value else {
        return Err(invalid("article requires a whole-article weighing table"));
    };
    let feed_source = take_string(&mut fields, "feed_source")?;
    let calibration_source = take_string(&mut fields, "calibration_source")?;
    let source = take_string(&mut fields, "source")?;
    let indicated_g = bounds(fields.remove("indicated_g").as_ref(), "article.indicated_g")?;
    let retained_slots = slot_evidence(fields.remove("retained"), "article.retained")?;
    let mut partial = BTreeMap::new();
    if let Some(value) = fields.remove("partial_retention") {
        let Value::Table(entries) = value else {
            return Err(invalid(
                "article.partial_retention requires a table of slot declarations",
            ));
        };
        for (slot, value) in entries {
            let Value::Table(mut fields) = value else {
                return Err(invalid(
                    "each partial retention needs a fraction and a source",
                ));
            };
            let fraction = take_string(&mut fields, "fraction")?.parse()?;
            let source = take_string(&mut fields, "source")?;
            no_extra(&fields, "partial retention")?;
            partial.insert(slot, RetainedFraction { fraction, source });
        }
    }
    let latent = fields.remove("latent");
    no_extra(&fields, "article")?;
    Ok((
        ArticleRecord {
            feed_source,
            calibration_source,
            source,
            indicated_g,
            retained_slots,
        },
        partial,
        latent,
    ))
}

impl WeighedBatchInput {
    pub fn from_toml(declared: &RecipeDecl, record_text: &str) -> FormulationResult<Self> {
        let mut fields = toml::parse(record_text)?;
        if take_string(&mut fields, "schema")? != "fchem.weighing.v1" {
            return Err(invalid("unsupported weighing schema"));
        }
        let origin = take_string(&mut fields, "origin")?;
        if !matches!(origin.as_str(), "illustrative" | "batch_record") {
            return Err(invalid("origin must be illustrative or batch_record"));
        }
        let formulation =
            FormulationId::from_display(&take_string(&mut fields, "formulation_id")?)?;
        let source = take_string(&mut fields, "source")?;
        let calibration = BalanceCalibration {
            source: take_string(&mut fields, "calibration_source")?,
            scale: multiplier(fields.remove("scale").as_ref(), "scale")?,
            offset_g: bounds(fields.remove("offset_g").as_ref(), "offset_g")?,
        };
        let programmed_total_g = take_string(&mut fields, "programmed_total_g")?.parse()?;
        let article = fields.remove("article").map(parse_article).transpose()?;
        let pu = fields
            .remove("pu")
            .map(|value| pu_context(value, programmed_total_g, &origin))
            .transpose()?
            .map(|context| declared.bind_pu(&context))
            .transpose()?;
        let Some(Value::Table(readings)) = fields.remove("indicated_g") else {
            return Err(invalid("missing indicated_g table"));
        };
        no_extra(&fields, "weighing")?;
        let mut indicated_g = BTreeMap::new();
        for (name, value) in readings {
            let range = bounds(Some(&value), &name)?;
            indicated_g.insert(name, range);
        }
        let compiled = match &pu {
            Some(batch) => batch.compiled().spec.clone(),
            None => declared.compile()?.spec,
        };
        let feed = WeighedFeed::bind(
            &compiled,
            WeighingRecord {
                formulation,
                source,
                programmed_total_g,
                calibration,
                indicated_g,
            },
        )?;
        let article = article
            .map(
                |(record, partial_retention, value)| -> FormulationResult<_> {
                    let latent = value
                        .map(|raw| parse_calorimetry(raw, &compiled))
                        .transpose()?;
                    Ok(FinishedArticleInput {
                        record,
                        partial_retention,
                        latent,
                    })
                },
            )
            .transpose()?;
        Ok(Self {
            compiled,
            origin,
            feed,
            pu,
            article,
        })
    }
}

impl WeighedLatentInput {
    /// Rebind every declared retention premise when a downstream calculation
    /// reconstructs this article. No partial loss is silently dropped.
    pub fn finish_article(&self) -> FormulationResult<WeighedArticle<'_>> {
        self.feed.finish_article_with_partial_retention(
            self.article.clone(),
            self.partial_retention.clone(),
        )
    }

    /// Check any declared PU balance before projecting the record to its retained PCM inventory.
    /// Whole-article mass closure alone cannot establish that the weighed chemistry is feasible.
    pub fn from_toml(declared: &RecipeDecl, record_text: &str) -> FormulationResult<Self> {
        let batch = WeighedBatchInput::from_toml(declared, record_text)?;
        let article = batch
            .article
            .ok_or_else(|| invalid("a final article weighing is required"))?;
        let finished = article.bind(&batch.feed)?;
        let latent = article
            .latent
            .ok_or_else(|| invalid("a retained capsule and a core DSC scan are required"))?;
        if let Some(pu) = &batch.pu {
            batch.feed.achieved_pu_index(pu.bound())?;
        }
        finished.intact_core_capacity(&batch.compiled, &latent.transfer, &latent.card)?;
        Ok(Self {
            compiled: batch.compiled,
            origin: batch.origin,
            feed: batch.feed,
            pu: batch.pu,
            article: article.record,
            partial_retention: article.partial_retention,
            transfer: latent.transfer,
            card: latent.card,
            repeat: latent.repeat,
        })
    }
}

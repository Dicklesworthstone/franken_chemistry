//! `fchem formulate recipe FILE --batch-g GRAMS`: how many grams of each ingredient a batch needs.
//!
//! The grams are the exact feed fractions of the answer times the batch size. `fchem formulate weighed` takes them as they are,
//! but for a recipe in grams only at the size of that recipe.

use std::collections::BTreeMap;

use fchem_elements::Rational;

use crate::commands::in_full;
use crate::envelope::{FEWER_DIGITS, Outcome, Refused};
use crate::json::Value;

pub(crate) const OPTION: &str = "--batch-g";

/// The batch size that stands after the option.
pub(crate) fn size(grams: &str) -> Result<Rational, Refused> {
    let number = in_full(grams);
    match number.as_deref().unwrap_or(grams).parse::<Rational>() {
        Ok(size) if size > Rational::ZERO => Ok(size),
        _ => Err(Refused::usage(
            format!("{OPTION} needs a number above zero, not {grams:?}"),
            "Write the size of the batch in grams, without a unit, such as `--batch-g 500`.",
        )),
    }
}

/// Add the field `batch` to the answer of `fchem formulate recipe`.
pub(crate) fn add(answer: &str, size: Rational) -> Outcome {
    let broken = |what: &str| Refused::internal(format!("the compiled recipe has no {what}"));
    let too_long = |_| {
        Refused::typed(
            "FCHEM-NUM-OVERFLOW",
            "the exact grams of this batch need more than 128 bits",
            FEWER_DIGITS,
        )
    };
    let mut record = Value::parse(answer).map_err(|_| broken("readable form"))?;
    let feed = record.at("bases.feed").ok_or_else(|| broken("feed"))?;
    let text = |value: &str| Value::Text(value.to_owned());
    let mut slots = Vec::new();
    let mut packages: BTreeMap<Option<&str>, Rational> = BTreeMap::new();
    for slot in record
        .get("slots")
        .and_then(Value::as_array)
        .unwrap_or_default()
    {
        let name = slot
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| broken("name for an ingredient"))?;
        let share: Rational = feed
            .get("fractions")
            .and_then(|shares| shares.get(name)?.as_str()?.parse().ok())
            .ok_or_else(|| broken("feed fraction for an ingredient"))?;
        let grams = share.checked_mul(size).map_err(too_long)?;
        let package = slot.get("package").and_then(Value::as_str);
        let sum = packages.entry(package).or_insert(Rational::ZERO);
        *sum = sum.checked_add(grams).map_err(too_long)?;
        slots.push(Value::Object(vec![
            ("name".to_owned(), text(name)),
            ("package".to_owned(), package.map_or(Value::Null, text)),
            ("programmed_g".to_owned(), text(&grams.to_string())),
        ]));
    }
    // What belongs to no part comes last, so that the parts add up to the batch. A recipe without parts has no list.
    let apart = packages
        .remove_entry(&None)
        .filter(|_| !packages.is_empty());
    let packages = packages
        .into_iter()
        .chain(apart)
        .map(|(package, grams)| {
            Value::Object(vec![
                ("package".to_owned(), package.map_or(Value::Null, text)),
                ("programmed_g".to_owned(), text(&grams.to_string())),
            ])
        })
        .collect();
    // A recipe in grams is one batch already. The reader has to see that this one has another size.
    let in_grams = feed.get("amount_unit").and_then(Value::as_str) == Some("g");
    let own = feed.get("total").filter(|_| in_grams).cloned();
    let batch = Value::Object(vec![
        ("programmed_total_g".to_owned(), text(&size.to_string())),
        ("recipe_total_g".to_owned(), own.unwrap_or(Value::Null)),
        ("slots".to_owned(), Value::Array(slots)),
        ("packages".to_owned(), Value::Array(packages)),
    ]);
    if let Value::Object(fields) = &mut record {
        fields.push(("batch".to_owned(), batch));
    }
    Ok(record.to_json())
}

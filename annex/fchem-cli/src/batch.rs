//! `fchem formulate recipe FILE --batch-g GRAMS`: how many grams of each ingredient a batch needs.
//!
//! The grams are the exact feed fractions of the answer times the batch size. `fchem formulate weighed` takes them as they are,
//! but for a recipe in grams only at the size of that recipe.

use std::collections::BTreeMap;

use fchem_elements::{Rational, RefusalCode};
use fchem_formulation::{AmountDecl, RecipeDecl, Role};

use crate::commands::in_full;
use crate::envelope::{FEWER_DIGITS, Outcome, Refused};
use crate::json::Value;

pub(crate) const OPTION: &str = "--batch-g";

/// Weighing and latent-heat reports use the programmed feed. Only a `from_index`
/// command makes that feed depend on a PU balance.
pub(crate) fn check_feed(recipe: &RecipeDecl) -> Result<(), Refused> {
    if recipe
        .slots
        .iter()
        .any(|s| s.amount == AmountDecl::FromIndex)
    {
        check_dose(recipe)?;
    }
    Ok(())
}

/// A card may retain assays outside the PU model. Apply the same positive-slot
/// rule as RecipeDecl::bind_pu before showing a dose or an achieved index.
pub(crate) fn check_dose(recipe: &RecipeDecl) -> Result<(), Refused> {
    if recipe.target_index.is_none() {
        return Ok(());
    }
    for slot in &recipe.slots {
        let Some(card) = &slot.card else { continue };
        // A successful from_index dose has a positive index and active-H balance.
        if slot.amount == AmountDecl::Exact(Rational::ZERO) {
            continue;
        }
        let role = slot.slot.role();
        let kind = if role != Role::Isocyanate && card.nco_content().is_some() {
            "nco_pct"
        } else if !matches!(role, Role::Water | Role::Isocyanate) {
            continue;
        } else if card.oh_number().is_some() {
            "oh_number"
        } else if card.acid_number().is_some() {
            "acid_number"
        } else if card.equivalent_weight().is_some() {
            "equivalent_weight"
        } else {
            continue;
        };
        return Err(Refused::typed(
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            format!(
                "the PU balance cannot account for {kind} on {} slot {:?}",
                role.name(),
                slot.name
            ),
            "Check the slot and its role. The balance counts NCO on the single isocyanate, water as H2O, and active hydrogen on the other reacting slots. Mixed chemistry needs a model that includes both contributions.",
        ));
    }
    Ok(())
}

// Overflow means that the entire spelling was valid, including a
// nonzero divisor. Even 0 / (an oversized integer) is a zero batch.
fn positive_overflow(text: &str) -> bool {
    let Some((n, d)) = text.split_once('/') else {
        return !text.starts_with('-');
    };
    n.starts_with('-') == d.starts_with('-') && n.bytes().any(|b| matches!(b, b'1'..=b'9'))
}

/// The batch size that stands after the option.
pub(crate) fn size(grams: &str) -> Result<Rational, Refused> {
    let number = in_full(grams);
    let text = number.as_deref().unwrap_or(grams);
    match text.parse::<Rational>() {
        Ok(size) if size > Rational::ZERO => Ok(size),
        Err(err) if err.code == RefusalCode::Overflow && positive_overflow(text) => {
            Err(Refused::typed(
                "FCHEM-NUM-OVERFLOW",
                format!("{OPTION} {grams:?} exceeds the exact 128-bit representation"),
                FEWER_DIGITS,
            ))
        }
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

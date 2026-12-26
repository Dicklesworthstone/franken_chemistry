//! The answer when the exact fractions have more digits than `Rational` holds.
//!
//! With data of four digits, five ingredients can be enough for that. [`Space`] searches in floating point, and
//! `fchem-admit` then checks each recipe and each bound in exact arithmetic with short numbers. So a range is a little too
//! wide here, never too narrow. Where the check does not succeed there is no answer, and the refusal of the exact
//! calculation stands.

use super::space::{Answer, End, Found, Middle, Mix, Row, Space, negative, outward, sum};
use super::{
    ARITHMETIC_ONLY_NOTE, ExtremumQuery, ExtremumSense, LimitKind, LimitsDoc, SCHEMA_OUTPUT,
    TargetKind, render_recipe_array, zero_denominator,
};
use crate::json;
use fchem_elements::Rational;

const RANGES: &str = "The exact fractions do not fit in 128 bits, so the ranges are rounded outwards. No recipe inside the limits goes beyond them, and a checked recipe comes within a hundred-thousandth of the largest number in the sum.";
const BOUNDS: &str = "The exact fractions do not fit in 128 bits, so each restored bound is rounded to the loose side. A checked recipe meets all limits with it.";

/// Digits after the point for a sum over `of`: about eight that count.
fn places(of: &[Rational]) -> u32 {
    let float = |value: &Rational| (value.numerator() as f64 / value.denominator() as f64).abs();
    let largest = of.iter().map(float).fold(0.0, f64::max);
    if largest > 0.0 {
        (8.0 - largest.log10().ceil()).clamp(2.0, 18.0) as u32
    } else {
        8
    }
}

fn scaled(of: &[Rational], scale: Rational) -> Found<Vec<Rational>> {
    let each = of.iter().map(|each| each.checked_mul(scale));
    Ok(each.collect::<Result<_, _>>()?)
}

fn range(low: Rational, high: Rational) -> String {
    format!("\"range\":{{\"lo\":\"{low}\",\"hi\":\"{high}\"}}")
}

/// The lowest and highest value over all recipes, with a recipe near each end.
struct Ends {
    low: End,
    high: End,
}

struct Rounded<'a> {
    doc: &'a LimitsDoc,
    space: Space,
}

/// `None` if there is no checked answer.
pub(super) fn answer(
    doc: &LimitsDoc,
    rows: Vec<Row>,
    query: Option<&ExtremumQuery>,
) -> Found<Option<String>> {
    let target = match query {
        Some(query) => Some((query, doc.resolve_target(&query.target)?)),
        None => None,
    };
    let divisors = doc.limits.iter().filter_map(|limit| match &limit.kind {
        LimitKind::Ratio { den, .. } => Some(den.clone()),
        _ => None,
    });
    let space = Space {
        ingredients: doc.slot_names(),
        rows,
        divisors: divisors.collect(),
    };
    let rounded = Rounded { doc, space };
    match rounded.space.answer()? {
        Answer::Conflict(rows) => rounded.conflict(&rows, query),
        Answer::Recipes(middle) if rounded.divides()? => rounded.recipes(&middle, target),
        _ => Ok(None),
    }
}

impl Rounded<'_> {
    /// Whether every recipe has some of each amount that a ratio divides by.
    fn divides(&self) -> Found<bool> {
        for limit in &self.doc.limits {
            let LimitKind::Ratio {
                den, denominator, ..
            } = &limit.kind
            else {
                continue;
            };
            if self.space.floor(den)? > Rational::ZERO {
                continue;
            }
            let mut none = self.space.with(Row {
                of: den.clone(),
                at_most: Rational::ZERO,
            });
            none.divisors.clear();
            return match none.answer()? {
                Answer::Recipes(middle) => Err(zero_denominator(
                    &limit.id,
                    denominator,
                    &self.doc.format_recipe_summary(&middle.recipe),
                )),
                _ => Ok(false),
            };
        }
        Ok(true)
    }

    fn ends(&self, of: &[Rational], middle: &Middle) -> Found<Option<Ends>> {
        let low = self.space.lowest(of, middle)?;
        let high = self.space.lowest(&negative(of)?, middle)?;
        let (Some(low), Some(high)) = (low, high) else {
            return Ok(None);
        };
        let places = places(of);
        Ok(Some(Ends {
            low: End {
                value: outward(low.value, places, false)?,
                mix: low.mix,
            },
            high: End {
                value: outward(high.value.checked_neg()?, places, true)?,
                mix: high.mix,
            },
        }))
    }

    /// One end of a ratio, with a recipe whose ratio is within a hundred-thousandth of the ratio's scale.
    fn ratio(
        &self,
        over: &[Rational],
        under: &[Rational],
        highest: bool,
        middle: &Middle,
    ) -> Found<Option<End>> {
        let Some(value) = self.space.ratio(over, under, highest, middle)? else {
            return Ok(None);
        };
        let as_f64 = |r: Rational| r.numerator() as f64 / r.denominator() as f64;
        let mid = quotient(over, under, &middle.recipe)?;
        let mut scale = as_f64(value).abs().max(as_f64(mid).abs());
        if scale == 0.0 {
            let max_over = over
                .iter()
                .copied()
                .map(as_f64)
                .fold(0.0_f64, |most, each| each.abs().max(most));
            let den_mid = as_f64(sum(under, &middle.recipe)?);
            scale = max_over / den_mid;
        }
        let near = 1e-5 * scale;
        let away = super::space::less(over, value, under)?;
        let away = if highest { negative(&away)? } else { away };
        let Some(End { mix, .. }) = self.space.lowest_where(&away, middle, |_, mix| {
            let gap = value.checked_sub(quotient(over, under, mix)?)?;
            Ok(as_f64(gap).abs() <= near)
        })?
        else {
            return Ok(None);
        };
        Ok(Some(End { value, mix }))
    }

    fn recipes(
        &self,
        middle: &Middle,
        target: Option<(&ExtremumQuery, TargetKind)>,
    ) -> Found<Option<String>> {
        let doc = self.doc;
        let mut found: Vec<Ends> = Vec::new();
        let mut asked: Option<(Rational, Mix)> = None;
        let mut take = |wanted: bool, ends: &Ends, value: &dyn Fn(&Mix) -> Found<Rational>| {
            if let (true, Some((query, _))) = (wanted, &target) {
                let mix = match query.sense {
                    ExtremumSense::Lowest => &ends.low.mix,
                    ExtremumSense::Highest => &ends.high.mix,
                };
                asked = Some((value(mix)?, mix.clone()));
            }
            Ok::<_, crate::envelope::Refused>(())
        };
        let is = |test: &dyn Fn(&TargetKind) -> bool| target.as_ref().is_some_and(|(_, t)| test(t));

        let mut shares = Vec::new();
        for (at, ingredient) in doc.ingredients.iter().enumerate() {
            let mut of = vec![Rational::ZERO; doc.ingredients.len()];
            of[at] = Rational::ONE;
            let Some(ends) = self.ends(&of, middle)? else {
                return Ok(None);
            };
            let wanted = is(&|t| matches!(t, TargetKind::Ingredient(it) if *it == at));
            take(wanted, &ends, &|mix| Ok(mix[at]))?;
            let range = range(ends.low.value, ends.high.value);
            shares.push(format!(
                "{{\"name\":{},{range}}}",
                json::string(&ingredient.name)
            ));
            found.push(ends);
        }
        let mut amounts = Vec::new();
        for name in &doc.universal_amounts {
            let of: Vec<Rational> = doc.ingredients.iter().map(|i| i.amounts[name]).collect();
            let Some(ends) = self.ends(&of, middle)? else {
                return Ok(None);
            };
            let wanted = is(&|t| matches!(t, TargetKind::Amount(it) if it == name));
            take(wanted, &ends, &|mix| sum(&of, mix))?;
            let range = range(ends.low.value, ends.high.value);
            amounts.push(format!("{{\"name\":{},{range}}}", json::string(name)));
            found.push(ends);
        }
        let mut ratios = Vec::new();
        for (at, limit) in doc.ratio_limits() {
            let LimitKind::Ratio {
                numerator,
                denominator,
                scale,
                num,
                den,
            } = &limit.kind
            else {
                continue;
            };
            let over = scaled(num, *scale)?;
            let low = self.ratio(&over, den, false, middle)?;
            let high = self.ratio(&over, den, true, middle)?;
            let (Some(low), Some(high)) = (low, high) else {
                return Ok(None);
            };
            let ends = Ends { low, high };
            let wanted = is(&|t| matches!(t, TargetKind::Ratio(it) if *it == at));
            take(wanted, &ends, &|mix| quotient(&over, den, mix))?;
            ratios.push(format!(
                "{{\"name\":{},\"numerator\":{},\"denominator\":{},\"scale\":\"{scale}\",{}}}",
                json::string(&limit.id),
                json::string(numerator),
                json::string(denominator),
                range(ends.low.value, ends.high.value),
            ));
            found.push(ends);
        }

        let extremum = match (&target, &asked) {
            (Some((query, kind)), Some((value, mix))) => format!(
                ",\"extremum\":{{\"sense\":{},\"target\":{},\"kind\":{},\"value\":\"{value}\",\"recipe\":{}}}",
                json::string(query.sense.as_str()),
                json::string(&query.target),
                json::string(kind.label()),
                render_recipe_array(doc, mix),
            ),
            (Some(_), None) => return Ok(None),
            (None, _) => String::new(),
        };
        let mixes: Vec<&Mix> = found
            .iter()
            .flat_map(|ends| [&ends.low.mix, &ends.high.mix])
            .collect();
        let recipe = self.space.between(middle, &mixes)?;
        Ok(Some(format!(
            "{{\"schema\":\"{SCHEMA_OUTPUT}\",\"ok\":true,\"status\":\"feasible\",\"scope\":{},\"recipe\":{}{extremum},\"ingredient_ranges\":[{}],\"amount_ranges\":[{}],\"ratio_ranges\":[{}],\"certificate\":{},\"notes\":{}}}",
            json::string(&doc.scope),
            render_recipe_array(doc, &recipe),
            shares.join(","),
            amounts.join(","),
            ratios.join(","),
            self.certificate(),
            json::strings(&[RANGES, ARITHMETIC_ONLY_NOTE]),
        )))
    }

    fn certificate(&self) -> String {
        format!(
            "{{\"kind\":\"rounded_bounds\",\"checked_by\":\"fchem-admit::enclosure::farkas\",\"rows\":{},\"cols\":{}}}",
            // The shares add up to 1 (two rows) and none is negative.
            self.space.rows.len() + 2 + self.space.ingredients.len(),
            self.space.ingredients.len(),
        )
    }

    /// The rows that belong to one side of a limit. An equal limit has two, and they only move together.
    fn moves(&self, row: usize) -> Vec<usize> {
        let one = self.doc.rows[row];
        if !one.side.is_equal() {
            return vec![row];
        }
        let rows = self.doc.rows.iter().enumerate();
        rows.filter(|(_, other)| other.limit_index == one.limit_index)
            .map(|(at, _)| at)
            .collect()
    }

    fn conflict(&self, rows: &[usize], query: Option<&ExtremumQuery>) -> Found<Option<String>> {
        let doc = self.doc;
        let mut items = Vec::new();
        for &at in rows {
            let row = doc.rows[at];
            let limit = &doc.limits[row.limit_index];
            let moved = self.moves(at);
            let others: Vec<usize> = (0..doc.rows.len()).filter(|k| !moved.contains(k)).collect();
            let mut space = self.space.clone();
            space.rows = others.iter().map(|&k| self.space.rows[k].clone()).collect();
            let (mut bound, mut more) = (None, Vec::new());
            match space.answer()? {
                Answer::Unclear | Answer::Zero => return Ok(None),
                Answer::Conflict(rows) => {
                    for row in rows {
                        let name = &doc.limits[doc.rows[others[row]].limit_index].id;
                        if !more.contains(name) {
                            more.push(name.clone());
                        }
                    }
                }
                Answer::Recipes(middle) => {
                    let Some(nearest) = self.nearest(&space, &moved, at, &middle)? else {
                        return Ok(None);
                    };
                    bound = Some(nearest);
                }
            }
            let shown = |value: Option<Rational>| {
                value.map_or_else(|| "null".to_owned(), |value| format!("\"{value}\""))
            };
            let change = bound.map(|bound| bound.checked_sub(row.current_bound));
            let change = change.transpose()?.map(|change| {
                if change.is_negative() {
                    change.checked_neg()
                } else {
                    Ok(change)
                }
            });
            items.push(format!(
                "{{\"limit\":{},\"bound\":{},\"current_bound\":\"{}\",\"direction\":{},\"required_change\":{},\"restored_bound\":{},\"enough\":{},\"secondary_conflict\":{}}}",
                json::string(&limit.id),
                json::string(row.side.bound_label()),
                row.current_bound,
                json::string(row.side.direction()),
                shown(change.transpose()?),
                shown(bound),
                bound.is_some(),
                json::strings(&more),
            ));
        }
        let mut notes = vec![
            "No recipe on the mass-fraction simplex meets all declared limits together.".to_owned(),
        ];
        if let Some(query) = query {
            notes.push(format!(
                "No recipe exists to evaluate --{} `{}`.",
                query.sense.as_str(),
                query.target
            ));
        }
        notes.extend([BOUNDS.to_owned(), ARITHMETIC_ONLY_NOTE.to_owned()]);
        Ok(Some(format!(
            "{{\"schema\":\"{SCHEMA_OUTPUT}\",\"ok\":true,\"status\":\"infeasible\",\"scope\":{},\"conflicts\":[{}],\"certificate\":{},\"notes\":{}}}",
            json::string(&doc.scope),
            items.join(","),
            self.certificate(),
            json::strings(&notes),
        )))
    }

    /// The nearest bound that lets the limit of row `at` fit `others`, tried with a recipe.
    fn nearest(
        &self,
        others: &Space,
        moved: &[usize],
        at: usize,
        middle: &Middle,
    ) -> Found<Option<Rational>> {
        let row = self.doc.rows[at];
        let upper = row.side.is_upper();
        let limit = &self.doc.limits[row.limit_index];
        let nearest = match &limit.kind {
            LimitKind::Ratio {
                scale, num, den, ..
            } => others.ratio(&scaled(num, *scale)?, den, !upper, middle)?,
            _ => {
                let floor = others.floor(&self.space.rows[at].of)?;
                Some(if upper { floor } else { floor.checked_neg()? })
            }
        };
        let Some(nearest) = nearest else {
            return Ok(None);
        };
        let most = match &limit.kind {
            LimitKind::Ratio { .. } => places(&[nearest]),
            _ => places(&self.space.rows[at].of),
        };
        for places in (most.saturating_sub(4)..=most).rev() {
            let bound = outward(nearest, places, upper)?;
            let mut space = others.clone();
            for &row in moved {
                let row = self.doc.constraint_for(self.doc.rows[row], Some(bound))?;
                space.rows.push(Row {
                    of: row.coeffs().to_vec(),
                    at_most: row.rhs(),
                });
            }
            if matches!(space.answer()?, Answer::Recipes(_)) {
                return Ok(Some(bound));
            }
        }
        Ok(None)
    }
}

fn quotient(over: &[Rational], under: &[Rational], mix: &[Rational]) -> Found<Rational> {
    Ok(sum(over, mix)?.checked_div(sum(under, mix)?)?)
}

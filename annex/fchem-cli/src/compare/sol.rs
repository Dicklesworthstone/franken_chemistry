//! `fchem compare sol`: which recipe leaves more uncured material, for every assay value and conversion in the ranges.
//!
//! The sol fraction is the root of an equation, so no list of corners holds its extremes.
//! [`fchem_rung_network::range`] bounds it over whole boxes of values and cuts the boxes until the order is proved or the
//! budget ends. This file names the inputs and puts the result into words. Every point it prints is solved again by the
//! network model's own solver.

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::{Rational, RationalInterval, Refusal};
use fchem_formulation::Role;
use fchem_rung_network::GroupSide;
use fchem_rung_network::range::{
    Part, RangedNetwork, RangedSpecies, STEPS, Settles, SolComparison, SolOrder, SolRange,
};

use super::{
    Kind, LABELS, PLACES, Quantity, Recipe, Verdict, arguments, both, decimal, dose_note,
    functionalities, functionality_json, interval, inward, list, lots, one_functionality, quoted,
    shared_slots, unpaired_twins, water_connects,
};
use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::sources::Sources;

/// Boxes looked at to decide the order, to bound a range, and for each part of one assay's range.
const TO_DECIDE: u32 = 20_000;
const TO_BOUND: u32 = 2_000;
const TO_SETTLE: u32 = 300;
/// How far the bounds of a range may lie from values that are reached.
const WIDTH: f64 = 2e-5;
/// How far the network model's own solution may lie from the bounds. Its inputs are rounded to 8 digits.
const AGREES: f64 = 1e-6;

const CONVERSION_UNIT: &str = "fraction of the scarcer groups";

/// One uncertain or exact input, in the order of the comparison's own list.
struct Input {
    name: String,
    /// Empty for a conversion.
    kind: Option<Kind>,
    range: RationalInterval,
}

impl Input {
    const fn unit(&self) -> &'static str {
        match self.kind {
            Some(kind) => kind.unit(),
            None => CONVERSION_UNIT,
        }
    }
    fn is_exact(&self) -> bool {
        self.range.lo() == self.range.hi()
    }
}

/// The comparison with the names of its inputs.
struct Named {
    pair: SolComparison,
    inputs: Vec<Input>,
}

impl Named {
    /// The stated quantity at one step. An equivalent weight is the inverse of what the search divides into steps.
    fn value(&self, input: usize, step: u32) -> Result<Rational, Refusal> {
        let stated = &self.inputs[input];
        match stated.kind {
            Some(Kind::EqWeight) => Rational::ONE.checked_div(self.pair.exact(input, step)?),
            _ => {
                let width = stated.range.hi().checked_sub(stated.range.lo())?;
                let share = Rational::new(step.into(), STEPS.into())?;
                stated.range.lo().checked_add(width.checked_mul(share)?)
            }
        }
    }

    fn verdict(&self) -> (Verdict, Vec<Vec<u32>>) {
        match self.pair.order(&self.pair.everywhere(), TO_DECIDE) {
            SolOrder::FirstHigher => (Verdict::AHigher, Vec::new()),
            SolOrder::SecondHigher => (Verdict::BHigher, Vec::new()),
            SolOrder::Equal => (Verdict::Equal, Vec::new()),
            SolOrder::NotSeparated { first, second } => {
                (Verdict::NotSeparated, vec![second, first])
            }
            SolOrder::Undecided => (Verdict::Undecided, Vec::new()),
        }
    }

    /// The network model's own solution must agree with the bounds at a point.
    fn check(&self, point: &[u32]) -> Result<(), Refused> {
        for (side, label) in LABELS.iter().enumerate() {
            let own = self.pair.solve_near(side, point)?.sol_fraction();
            let said = self.pair.sol_at(side, point);
            if own.lo() > said.hi() + AGREES || own.hi() < said.lo() - AGREES {
                return Err(Refused::internal(format!(
                    "recipe {label} has another sol fraction here than in the network model"
                )));
            }
        }
        Ok(())
    }

    fn witness(&self, point: &[u32]) -> Result<String, Refused> {
        self.check(point)?;
        let sides: Vec<String> = LABELS
            .iter()
            .enumerate()
            .map(|(side, label)| {
                let sol = self.pair.sol_at(side, point);
                let [lo, hi] = outward([sol.lo(), sol.hi()], 1e6);
                format!("\"{label}\":{{\"lo\":\"{lo:.6}\",\"hi\":\"{hi:.6}\"}}")
            })
            .collect();
        let mut at = Vec::new();
        for (index, input) in self.inputs.iter().enumerate() {
            if !input.is_exact() {
                at.push(format!(
                    "{{\"assay\":{},\"value\":{},\"unit\":{}}}",
                    json::string(&input.name),
                    quoted(self.value(index, point[index])?),
                    json::string(input.unit())
                ));
            }
        }
        Ok(format!("{{{},\"at\":{}}}", sides.join(","), list(at)))
    }
}

/// What stays of one recipe when everything volatile has evaporated, as mass shares of that film.
struct DryFilm<'a> {
    /// The reactive ingredients and water. The sol fraction is a share of these.
    reactive: f64,
    /// Every additive without reactive groups. Nothing ties it to the network, so all of it is loose.
    additives: Vec<(&'a str, f64)>,
    solids: Vec<(&'a str, f64)>,
    /// Not in the film. Also as a share of its mass.
    evaporated: Vec<(&'a str, f64)>,
}

fn total(parts: &[(&str, f64)]) -> f64 {
    parts.iter().map(|(_, share)| share).sum()
}

fn shares(parts: &[(&str, f64)]) -> String {
    let each = parts.iter();
    let each = each.map(|(name, share)| format!("{}:\"{share:.4}\"", json::string(name)));
    format!("{{{}}}", each.collect::<Vec<_>>().join(","))
}

impl<'a> DryFilm<'a> {
    fn of(recipe: &'a Recipe) -> Self {
        let counted = recipe.slots_with_assays();
        let mut reactive = 0.0;
        let (mut additives, mut solids, mut evaporated) = (Vec::new(), Vec::new(), Vec::new());
        for slot in &recipe.decl.slots {
            let (name, grams) = (
                slot.name.as_str(),
                recipe.compiled.spec.amounts()[&slot.name],
            );
            if grams.is_zero() {
                continue;
            }
            let grams = grams.numerator() as f64 / grams.denominator() as f64;
            match slot.slot.role() {
                _ if counted.contains(name) => reactive += grams,
                Role::Water => reactive += grams,
                _ if slot.slot.volatile() => evaporated.push((name, grams)),
                Role::Filler | Role::PcmCapsule | Role::Matrix => solids.push((name, grams)),
                // A polyol, extender, crosslinker or isocyanate without an assay does not compile.
                _ => additives.push((name, grams)),
            }
        }
        let film = reactive + total(&additives) + total(&solids);
        let parts = additives.iter_mut().chain(&mut solids);
        for (_, grams) in parts.chain(&mut evaporated) {
            *grams /= film;
        }
        Self {
            reactive: reactive / film,
            additives,
            solids,
            evaporated,
        }
    }

    /// Bounds of the loose share, to `PLACES` decimals.
    fn loose(&self, sol: &SolRange) -> [f64; 2] {
        // Far more than the rounding of the sums.
        const SLACK: f64 = 1e-12;
        let additives = total(&self.additives);
        let ends = [(sol.bounds.lo(), -SLACK), (sol.bounds.hi(), SLACK)].map(|(sol, slack)| {
            let share = sol * self.reactive + additives;
            if sol >= 1.0 {
                // Without a network nothing holds the fillers either.
                1.0
            } else if share == 0.0 {
                0.0
            } else {
                (share + slack).clamp(0.0, 1.0)
            }
        });
        outward(ends, 10_f64.powi(PLACES.cast_signed()))
    }
}

/// The loose shares of both dry films as JSON, and a sentence if their ranges do not overlap.
fn dry_films(recipes: &[Recipe; 2], ranges: &[SolRange; 2]) -> (String, String) {
    let films = [0, 1].map(|side| DryFilm::of(&recipes[side]));
    let loose = [0, 1].map(|side| films[side].loose(&ranges[side]));
    let more = [0, 1]
        .into_iter()
        .find(|&side| loose[side][0] > loose[1 - side][1]);
    let sentence = more.map_or_else(String::new, |side| {
        let [[lo, hi], [other_lo, other_hi]] =
            [side, 1 - side].map(|side| loose[side].map(|share| 100.0 * share));
        format!(
            " In the whole dry film, additives and fillers included, recipe {} keeps more loose material: {lo:.2} to {hi:.2}% against {other_lo:.2} to {other_hi:.2}%.",
            LABELS[side]
        )
    });
    let share = loose.map(|[lo, hi]| format!("{{\"lo\":\"{lo:.4}\",\"hi\":\"{hi:.4}\"}}"));
    let additives = films.each_ref().map(|film| shares(&film.additives));
    let solids = films.each_ref().map(|film| shares(&film.solids));
    let evaporated = films.each_ref().map(|film| shares(&film.evaporated));
    let json = format!(
        "{{\"loose_share\":{{\"A\":{},\"B\":{},\"unit\":\"mass fraction of the dry film\"}},\"more_in\":{},\"additives\":{{\"A\":{},\"B\":{}}},\"solids\":{{\"A\":{},\"B\":{}}},\"evaporated\":{{\"A\":{},\"B\":{}}},\"counted\":{}}}",
        share[0],
        share[1],
        more.map_or("null".to_owned(), |side| json::string(LABELS[side])),
        additives[0],
        additives[1],
        solids[0],
        solids[1],
        evaporated[0],
        evaporated[1],
        json::string(
            "Loose are the sol of the network and all additives without reactive groups. Outside the network, what the recipe calls volatile counts as evaporated, and so does a solvent unless the recipe says otherwise. Fillers and capsules stay in the film, and the network holds them. Below the gel point there is no network, and the whole film is loose. Every number is a mass divided by that of the dry film."
        )
    );
    (json, sentence)
}

/// Both ends in steps of `1/unit`, rounded outwards. Zero and one stay what they are.
fn outward([lo, hi]: [f64; 2], unit: f64) -> [f64; 2] {
    let whole = |v: f64| v.fract() == 0.0;
    // One step outwards first, so the scaling cannot round a bound inwards.
    let lo = if whole(lo) {
        lo
    } else {
        (lo * unit).next_down().floor() / unit
    };
    let hi = if whole(hi) {
        hi
    } else {
        (hi * unit).next_up().ceil() / unit
    };
    // Adding zero turns -0 into 0.
    [lo + 0.0, hi + 0.0]
}

/// A range to `PLACES` decimals. `attained` says that some input values come within two units of either end.
fn range_json(range: &SolRange) -> String {
    let unit = 10_f64.powi(PLACES.cast_signed());
    let [lo, hi] = outward([range.bounds.lo(), range.bounds.hi()], unit);
    let near = |end: f64, reached: f64| (end - reached).abs() <= 2.0 / unit;
    format!(
        "\"lo\":\"{lo:.4}\",\"hi\":\"{hi:.4}\",\"attained\":{}",
        near(lo, range.reached[0]) && near(hi, range.reached[1])
    )
}

/// Whether the separate ranges have a value in common, or `None` when the bounds are too loose to tell.
fn overlap(verdict: Verdict, ranges: &[SolRange; 2], anything_shared: bool) -> Option<bool> {
    let [a, b] = ranges;
    let meets = a.reached[0] <= b.reached[1] && b.reached[0] <= a.reached[1];
    match verdict {
        Verdict::NotSeparated | Verdict::Equal => Some(true),
        _ if meets => Some(true),
        // Without a shared input every pair of values is possible, so a settled order leaves no overlap.
        Verdict::AHigher | Verdict::BHigher if !anything_shared => Some(false),
        _ if a.bounds.intersect(b.bounds).is_none() => Some(false),
        _ => None,
    }
}

/// Turn both recipes into networks over one list of inputs.
fn name_inputs(
    recipes: &[Recipe; 2],
    groups: &[BTreeMap<String, u32>; 2],
    shared: &BTreeMap<String, String>,
    conversion: [RationalInterval; 2],
    same_conversion: bool,
) -> Result<Named, Refused> {
    one_functionality(groups, shared)?;
    let mut inputs = Vec::new();
    let mut ranges = Vec::new();
    // The inputs that count the groups of each slot.
    let mut counted: [BTreeMap<&str, Vec<usize>>; 2] = Default::default();
    for lot in lots(recipes, shared)? {
        let per_gram = |value| lot.kind.amount(Rational::ONE, value);
        let (a, b) = (per_gram(lot.range.lo())?, per_gram(lot.range.hi())?);
        ranges.push(RationalInterval::new(a.min(b), a.max(b))?);
        for (counted, user) in counted.iter_mut().zip(lot.users) {
            if let Some(stated) = user {
                counted
                    .entry(stated.slot.as_str())
                    .or_default()
                    .push(inputs.len());
            }
        }
        inputs.push(Input {
            name: format!("{} {}", lot.name, lot.kind.name()),
            kind: Some(lot.kind),
            range: lot.range,
        });
    }
    // Equal and exactly known is the same value, whatever the options say.
    let one_conversion = same_conversion
        || conversion[0] == conversion[1] && conversion[0].lo() == conversion[0].hi();
    let mut at = [0; 2];
    for side in [0, 1] {
        if side == 1 && one_conversion {
            at[1] = at[0];
            continue;
        }
        at[side] = inputs.len();
        ranges.push(conversion[side]);
        inputs.push(Input {
            name: if one_conversion {
                "A+B:conversion".to_owned()
            } else {
                format!("{}:conversion", LABELS[side])
            },
            kind: None,
            range: conversion[side],
        });
    }
    let mut networks = Vec::new();
    for (side, recipe) in recipes.iter().enumerate() {
        let mut species = Vec::new();
        for (slot, eq_per_gram) in &counted[side] {
            let isocyanate = recipe
                .stated
                .iter()
                .any(|s| s.slot == *slot && s.kind == Kind::Nco);
            species.push(RangedSpecies {
                side: if isocyanate {
                    GroupSide::B
                } else {
                    GroupSide::A
                },
                functionality: groups[side][*slot],
                mass_g: recipe.compiled.spec.amounts()[*slot],
                fixed_eq: Rational::ZERO,
                eq_per_gram: eq_per_gram.clone(),
            });
        }
        if !recipe.water_g.is_zero() {
            species.push(RangedSpecies {
                side: GroupSide::A,
                functionality: 2,
                mass_g: recipe.water_g,
                fixed_eq: recipe.water_eq,
                eq_per_gram: Vec::new(),
            });
        }
        networks.push(RangedNetwork {
            species,
            conversion: at[side],
        });
    }
    let [a, b] = <[RangedNetwork; 2]>::try_from(networks)
        .map_err(|_| Refused::internal("a comparison has two recipes"))?;
    Ok(Named {
        pair: SolComparison::new([a, b], ranges)?,
        inputs,
    })
}

/// Where in its range an exact value would settle the comparison: words, and the two ends.
fn region(named: &Named, input: usize, part: Part) -> Result<(String, RationalInterval), Refusal> {
    let (a, b) = (named.value(input, part.from)?, named.value(input, part.to)?);
    let stated = named.inputs[input].range;
    let ends = RationalInterval::new(a.min(b), a.max(b))?;
    // Rounded into the part, so that the printed limit is itself settled.
    let [from, to] = inward(ends);
    let words = match (ends.lo() == stated.lo(), ends.hi() == stated.hi()) {
        (true, true) => "anywhere in its range".to_owned(),
        (true, false) => format!("{to} or less"),
        (false, true) => format!("{from} or more"),
        (false, false) => format!("from {from} to {to}"),
    };
    Ok((words, ends))
}

/// What one more exact value could do for an open comparison.
struct Prospect {
    input: usize,
    parts: Vec<Part>,
    /// Shares of the stated range that are proved to answer the question, and that stay open.
    settled: f64,
    open: f64,
}

fn prospects(named: &Named) -> Result<Vec<Prospect>, Refusal> {
    let mut found = named
        .inputs
        .iter()
        .enumerate()
        .filter(|(_, input)| !input.is_exact())
        .map(|(input, _)| {
            let parts = named.pair.settles(input, TO_SETTLE);
            let (mut settled, mut open) = (0.0, 0.0);
            for part in &parts {
                // Not the share of the steps: an equivalent weight is the inverse of what they divide.
                let share =
                    width(region(named, input, *part)?.1) / width(named.inputs[input].range);
                match part.settles {
                    Settles::FirstHigher | Settles::SecondHigher | Settles::Equal => {
                        settled += share
                    }
                    Settles::Open => open += share,
                    Settles::Nothing => {}
                }
            }
            Ok(Prospect {
                input,
                parts,
                settled,
                open,
            })
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    // Stable, so equal shares keep the files' order.
    found.sort_by(|a, b| b.settled.total_cmp(&a.settled));
    Ok(found)
}

fn width(range: RationalInterval) -> f64 {
    let [lo, hi] = [range.lo(), range.hi()].map(|v| v.numerator() as f64 / v.denominator() as f64);
    hi - lo
}

/// The assays as JSON, what to measure next, and the advice.
fn what_could_settle(named: &Named) -> Result<(Vec<String>, Vec<String>, String), Refusal> {
    let (mut inputs, mut next) = (Vec::new(), Vec::new());
    let mut open = false;
    for prospect in prospects(named)? {
        let input = &named.inputs[prospect.input];
        let (mut when, mut outcomes) = (Vec::new(), Vec::new());
        for part in prospect.parts {
            let label = match part.settles {
                Settles::FirstHigher => "A",
                Settles::SecondHigher => "B",
                Settles::Equal => "neither",
                Settles::Nothing | Settles::Open => continue,
            };
            let (words, ends) = region(named, prospect.input, part)?;
            when.push(format!(
                "{{\"higher\":\"{label}\",\"result\":{},\"range\":{}}}",
                json::string(&words),
                interval(ends)
            ));
            outcomes.push(if part.settles == Settles::Equal {
                format!("both are the same if it is {words}")
            } else {
                format!("recipe {label} is higher if it is {words}")
            });
        }
        open |= prospect.open > 0.0;
        inputs.push(format!(
            "{{\"assay\":{},\"unit\":{},\"lo\":{},\"hi\":{},\"could_settle\":{},\"settling_share_of_range\":\"{:.4}\",\"open_share_of_range\":\"{:.4}\",\"settles_when\":{}}}",
            json::string(&input.name),
            json::string(input.unit()),
            json::string(&decimal(input.range.lo(), false)),
            json::string(&decimal(input.range.hi(), true)),
            !outcomes.is_empty(),
            prospect.settled,
            // Rounded up, so that a small open part never reads as none. Adding zero turns -0 into 0.
            (prospect.open * 1e4 - 1e-6).ceil() / 1e4 + 0.0,
            list(when)
        ));
        if !outcomes.is_empty() {
            next.push(format!("{}: {}", input.name, outcomes.join(", ")));
        }
    }
    let advice = match (next.first(), open) {
        (Some(first), _) => format!("Measure {first}."),
        (None, false) => "No single measurement can settle it, whatever it shows.".to_owned(),
        (None, true) => "No single measurement was found that settles it.".to_owned(),
    };
    Ok((inputs, next, advice))
}

pub(crate) fn sol(args: &[String], sources: &Sources) -> Outcome {
    let parsed = arguments(Quantity::Sol, args)?;
    let recipes = both(&parsed.files, sources)?;
    water_connects(&recipes, &parsed)?;
    let groups = functionalities(&recipes, &parsed)?;
    let [Some(a), Some(b)] = parsed.conversion else {
        return Err(Refused::typed(
            "FCHEM-ID-MISSING-AXIS",
            "the sol fraction depends on how far the reaction went, and no conversion is stated for each recipe",
            "Add --conversion LO,HI: the share of the groups that run out first which has reacted, as fractions.",
        ));
    };
    if parsed.same_conversion && a != b {
        return Err(Refused::usage(
            "--same-conversion needs one range for both recipes",
            "Give --conversion LO,HI once, without A: or B:.",
        ));
    }
    let shared = shared_slots(&recipes, &parsed.shared)?;
    let build = |shared: &BTreeMap<String, String>| {
        name_inputs(&recipes, &groups, shared, [a, b], parsed.same_conversion)
    };
    let named = build(&shared)?;
    let everywhere = named.pair.everywhere();
    for end in [0, 1] {
        named.check(&everywhere.iter().map(|ends| ends[end]).collect::<Vec<_>>())?;
    }
    let (verdict, points) = named.verdict();
    let ranges = [0, 1].map(|side| named.pair.range(side, WIDTH, TO_BOUND));
    let difference = named.pair.difference_range(WIDTH, TO_BOUND);
    let contradicted = match verdict {
        Verdict::AHigher => difference.reached[0] <= 0.0,
        Verdict::BHigher => difference.reached[1] >= 0.0,
        Verdict::Equal => difference.reached[0] < 0.0 || difference.reached[1] > 0.0,
        Verdict::NotSeparated | Verdict::Undecided => false,
    };
    if contradicted {
        return Err(Refused::internal(
            "a pair of batches inside the ranges contradicts the verdict",
        ));
    }
    let separated = matches!(verdict, Verdict::AHigher | Verdict::BHigher);
    let overlap = overlap(
        verdict,
        &ranges,
        !shared.is_empty() || parsed.same_conversion,
    );
    let name = Quantity::Sol.name();
    let mut answer = verdict.sentence(name);
    if separated && overlap == Some(true) {
        answer.push_str(
            " Their separate ranges overlap, but an input that both share moves both recipes together, so the overlap never happens in one pair of batches.",
        );
    }
    let (dry_film, in_the_film) = dry_films(&recipes, &ranges);
    answer.push_str(&in_the_film);
    let (inputs, next, mut advice) = if matches!(verdict, Verdict::NotSeparated) {
        let (inputs, next, mut advice) = what_could_settle(&named)?;
        if !next.is_empty() {
            advice.push_str(&dose_note(&recipes));
        }
        (inputs, next, advice)
    } else {
        let stated = named.inputs.iter().filter(|input| !input.is_exact());
        let stated = stated.map(|input| {
            format!(
                "{{\"assay\":{},\"unit\":{},\"lo\":{},\"hi\":{}}}",
                json::string(&input.name),
                json::string(input.unit()),
                json::string(&decimal(input.range.lo(), false)),
                json::string(&decimal(input.range.hi(), true)),
            )
        });
        let advice = if verdict == Verdict::Undecided && named.inputs.iter().all(Input::is_exact) {
            "Every input is one exact value, so no measurement can help. The two sol fractions are the same, or too close to tell apart here."
        } else if verdict == Verdict::Undecided {
            "Narrow the ranges. The two recipes come too close to each other somewhere in them."
        } else {
            "Nothing more needs measuring for this question."
        };
        (stated.collect(), Vec::new(), advice.to_owned())
    };

    // The files name ingredients, not lots, so say what one lot of each would change.
    let twins = unpaired_twins(&recipes, &shared);
    let mut one_lot = "null".to_owned();
    if !twins.is_empty() {
        let mut all = shared.clone();
        all.extend(twins.iter().cloned());
        let flags: Vec<String> = twins
            .iter()
            .map(|(a, b)| {
                if a == b {
                    format!("--shared {a}")
                } else {
                    format!("--shared {a}={b}")
                }
            })
            .collect();
        let options = json::string(&flags.join(" "));
        one_lot = match build(&all) {
            Err(refused) => format!(
                "{{\"options\":{options},\"refused\":{}}}",
                json::string(&refused.what)
            ),
            Ok(other) => {
                let (then, _) = other.verdict();
                if then != verdict {
                    advice.push_str(&format!(
                        " If both batches use one lot of each common ingredient, add {}: {}",
                        flags.join(" "),
                        then.sentence(name)
                    ));
                }
                format!(
                    "{{\"options\":{options},\"verdict\":{}}}",
                    json::string(then.as_str())
                )
            }
        };
    }

    let witnesses = points
        .iter()
        .map(|point| named.witness(point))
        .collect::<Result<Vec<_>, _>>()?;
    let exact: Vec<String> = named
        .inputs
        .iter()
        .filter(|input| input.is_exact())
        .map(|input| input.name.clone())
        .collect();
    // What has no reactive groups is in neither the network nor the sol.
    let left_out = [0, 1].map(|side| {
        let counted: BTreeSet<&str> = recipes[side].slots_with_assays();
        let names: Vec<&str> = recipes[side]
            .compiled
            .spec
            .amounts()
            .iter()
            .filter(|(slot, grams)| {
                !grams.is_zero()
                    && !counted.contains(slot.as_str())
                    && !recipes[side].is_water(slot)
            })
            .map(|(slot, _)| slot.as_str())
            .collect();
        json::strings(&names)
    });
    let pairs_used = shared
        .iter()
        .map(|(a, b)| format!("{{\"A\":{},\"B\":{}}}", json::string(a), json::string(b)));
    let ids = [0, 1].map(|i| json::string(&recipes[i].compiled.spec.id().display()));
    let unit = json::string(Quantity::Sol.unit());
    Ok(format!(
        "{{\"schema\":\"fchem.compare.v1\",\"quantity\":{},\"answer\":{},\"verdict\":{},\"advice\":{},\"ranges\":{{\"A\":{{{}}},\"B\":{{{}}},\"unit\":{unit}}},\"ranges_overlap\":{},\"difference\":{{\"bounds\":{{{}}},\"unit\":{unit}}},\"witnesses\":{},\"assays\":{},\"next_measurements\":{},\"shared_lots\":{},\"same_conversion\":{},\"if_one_lot_each\":{one_lot},\"stated_as_one_value\":{},\"formulation_ids\":{{\"A\":{},\"B\":{}}},\"model\":\"Miller-Macosko sol fraction of an ideal A-B network: equal reactivity, random bonds, no loops. Conversion is that of the groups that run out first.\",\"declared_functionality\":{{{}}},\"not_in_the_network\":{{\"A\":{},\"B\":{}}},\"dry_film\":{dry_film},\"assumptions\":{}}}",
        json::string(name),
        json::string(&answer),
        json::string(verdict.as_str()),
        json::string(&advice),
        range_json(&ranges[0]),
        range_json(&ranges[1]),
        overlap.map_or("null".to_owned(), |known| known.to_string()),
        range_json(&difference),
        list(witnesses),
        list(inputs),
        json::strings(&next),
        list(pairs_used),
        parsed.same_conversion,
        json::strings(&exact),
        ids[0],
        ids[1],
        functionality_json(&groups),
        left_out[0],
        left_out[1],
        json::strings(&[
            "Every true value lies inside its stated range.",
            "Ingredients are separate lots unless --shared says otherwise, and each batch has its own conversion unless --same-conversion is given.",
            "Masses are the commanded ones. Weighing error is not included.",
            "The sol fraction is a share of the reactive ingredients and water. Fillers, capsules and additives without reactive groups are left out.",
            "Water keeps its whole mass in the network. The carbon dioxide that leaves is not subtracted.",
            "The bounds are proved by interval arithmetic for this model. A real network has loops and side reactions, so its sol fraction differs.",
            "The settling results are for an exact measurement. The whole error range of a real one must clear the limit.",
            "The settling share is a share of the stated range, not a probability. The open share was not decided either way.",
        ])
    ))
}

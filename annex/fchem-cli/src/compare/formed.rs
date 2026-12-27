//! Does the whole range of one coating recipe clear a strict gel threshold and a sol limit?

use std::collections::BTreeMap;

use fchem_elements::{Rational as Q, RationalInterval as Bounds};
use fchem_rung_network::digits;
use fchem_rung_network::range::formation::{Coverage, Formation, assess};

use super::{Recipe, interval, list, sol, stated_range};
use crate::envelope::{Outcome, Refused};
use crate::json::{self, string};
use crate::sources::Sources;

pub(crate) const USAGE: &str = "fchem network formed RECIPE|- --functionality SLOT=F ... --conversion LO,HI [--water-network bifunctional-linker] [--sol-max FRACTION [--locate-conversion]]";

struct Question {
    groups: BTreeMap<String, u32>,
    conversion: Bounds,
    water: bool,
    limit: Option<Q>,
    locate: bool,
}

fn missing(reason: impl Into<String>, next: impl Into<String>) -> Refused {
    Refused::typed("FCHEM-ID-MISSING-AXIS", reason, next)
}

fn parse(args: &[String]) -> Result<Question, Refused> {
    let usage = |why: String| Refused::usage(why, format!("Usage: {USAGE}"));
    let Some((file, rest)) = args.split_first().filter(|(p, _)| !p.starts_with("--")) else {
        return Err(usage("give one recipe before the options".to_owned()));
    };
    let mut groups = BTreeMap::new();
    let (mut conversion, mut limit) = (None, None);
    let (mut water, mut locate) = (false, false);
    let mut flags = rest.iter();
    while let Some(flag) = flags.next() {
        let mut take = || {
            flags
                .next()
                .filter(|s| !s.starts_with("--"))
                .ok_or_else(|| usage(format!("{flag} needs a value")))
        };
        match flag.as_str() {
            "--functionality" => {
                let text = take()?;
                let bad = || {
                    usage(format!(
                        "expected SLOT=F with 1 to 64 groups per molecule, found {text:?}"
                    ))
                };
                let (name, n) = text
                    .split_once('=')
                    .filter(|(s, _)| !s.trim().is_empty() && super::one_side(s).0.is_none())
                    .ok_or_else(bad)?;
                let f = n
                    .parse::<u32>()
                    .ok()
                    .filter(|v| (1..=64).contains(v))
                    .ok_or_else(bad)?;
                if groups.insert(name.to_owned(), f).is_some() {
                    return Err(usage(format!("--functionality names {name} twice")));
                }
            }
            "--conversion" if conversion.is_none() => {
                let value = take()?;
                let expanded = value.split_once(',').and_then(|(a, b)| {
                    let lo = crate::commands::in_full(a.trim());
                    let hi = crate::commands::in_full(b.trim());
                    (lo.is_some() || hi.is_some()).then(|| {
                        format!(
                            "{},{}",
                            lo.as_deref().unwrap_or(a),
                            hi.as_deref().unwrap_or(b)
                        )
                    })
                });
                let p = stated_range(
                    flag,
                    expanded.as_deref().unwrap_or(value),
                    "Give the fraction of the limiting groups that reacted, as LO,HI. Repeat an exact value.",
                )?;
                if p.lo() <= Q::ZERO || p.hi() > Q::ONE {
                    return Err(usage(format!(
                        "--conversion {value} must be above zero and at most one"
                    )));
                }
                conversion = Some(p);
            }
            "--water-network" if !water => {
                let value = take()?;
                if value != "bifunctional-linker" {
                    return Err(usage(format!(
                        "expected bifunctional-linker for water, found {value:?}"
                    )));
                }
                water = true;
            }
            "--sol-max" if limit.is_none() => {
                let value = take()?;
                let v = crate::commands::in_full(value)
                    .as_deref()
                    .unwrap_or(value)
                    .parse::<Q>()?;
                if !(Q::ZERO..=Q::ONE).contains(&v) {
                    return Err(usage(format!(
                        "--sol-max needs a mass fraction from 0 to 1, found {value:?}"
                    )));
                }
                limit = Some(v);
            }
            "--locate-conversion" if !locate => locate = true,
            "--conversion" | "--water-network" | "--sol-max" | "--locate-conversion" => {
                return Err(usage(format!("repeated {flag}")));
            }
            _ => {
                return Err(usage(format!(
                    "unexpected argument {flag:?} after recipe {file:?}"
                )));
            }
        }
    }
    if locate && limit.is_none() {
        return Err(usage(
            "--locate-conversion needs an explicit --sol-max".to_owned(),
        ));
    }
    if groups.is_empty() {
        return Err(missing(
            "no reactive group counts",
            "Add --functionality SLOT=F for each reacting grade, including the isocyanate.",
        ));
    }
    let conversion = conversion.ok_or_else(|| {
        missing(
            "no conversion range",
            "Add --conversion LO,HI for the share of the limiting groups that reacted.",
        )
    })?;
    Ok(Question {
        groups,
        conversion,
        water,
        limit,
        locate,
    })
}

/// Check the options before waiting on a file or open input pipe.
pub(crate) fn takes_input(args: &[String]) -> bool {
    parse(args).is_ok()
}

fn evaluate(recipe: &Recipe, question: &Question) -> Result<Formation, Refused> {
    let expected = recipe.slots_with_assays();
    for slot in question.groups.keys() {
        if !expected.contains(slot.as_str()) {
            return Err(Refused::usage(
                format!("{slot:?} has no reacting grade in this recipe"),
                format!(
                    "The slots with group assays are {}.",
                    expected.iter().copied().collect::<Vec<_>>().join(", ")
                ),
            ));
        }
    }
    for slot in expected {
        if !question.groups.contains_key(slot) {
            return Err(missing(
                format!("no group count for {slot}"),
                format!("Add --functionality {slot}=F using the number of groups per molecule."),
            ));
        }
    }
    if !recipe.water_g.is_zero() && !question.water {
        return Err(missing(
            "the recipe contains water",
            "Add --water-network bifunctional-linker if each water molecule links two groups.",
        ));
    }
    let mut inputs = Vec::new();
    let mut counted = BTreeMap::<&str, Vec<usize>>::new();
    for item in &recipe.stated {
        let a = item.kind.amount(Q::ONE, item.range.lo())?;
        let b = item.kind.amount(Q::ONE, item.range.hi())?;
        counted.entry(&item.slot).or_default().push(inputs.len());
        inputs.push(Bounds::new(a.min(b), a.max(b))?);
    }
    let net = sol::network(recipe, &question.groups, &counted, inputs.len());
    inputs.push(question.conversion);
    Ok(assess(net, inputs, question.limit, question.locate)?)
}

fn coverage(v: Coverage) -> &'static str {
    match v {
        Coverage::All => "all",
        Coverage::None => "none",
        Coverage::Mixed => "mixed",
        Coverage::Unresolved => "unresolved",
    }
}

fn optional(value: Option<Q>) -> String {
    value.map_or_else(|| "null".to_owned(), |x| string(&digits(x)))
}

fn answers(result: &Formation) -> (&'static str, &'static str) {
    match result.formed {
        None => (
            "No sol limit was set. Only the gel test has a decision.",
            "Set --sol-max to your maximum soluble mass fraction for a joint test.",
        ),
        Some(Coverage::All) => (
            "Every allowed batch gels and stays within the sol limit in this model.",
            "Check gelation by rheometry. On the same batch, measure extractables and test for network damage.",
        ),
        Some(Coverage::None) if result.gel == Coverage::None => (
            "No allowed batch exceeds the ideal gel point.",
            "Check the functionality and conversion before testing the soluble fraction.",
        ),
        Some(Coverage::None) => (
            "Every allowed batch exceeds the sol limit in this model.",
            "Check the reacted fraction of the limiting groups and the mass extracted after cure.",
        ),
        Some(Coverage::Mixed) => (
            "Some allowed batches meet both conditions and others fail.",
            "Measure conversion and the group assays on the same batch. Keep their measurement errors.",
        ),
        Some(Coverage::Unresolved) => (
            "The sol bounds leave the decision open.",
            "Narrow the assay and conversion ranges. Test for incomplete extraction and network damage.",
        ),
    }
}

fn limits(values: [f64; 2]) -> String {
    let [low, high] = sol::outward(values, 1e8);
    format!(r#"{{"lo":"{low:.8}","hi":"{high:.8}"}}"#)
}

pub(crate) fn run(args: &[String], sources: &Sources) -> Outcome {
    let question = parse(args)?;
    let recipe = Recipe::read(&args[0], &args[0], sources)?.reactive(&args[0])?;
    let result = evaluate(&recipe, &question)?;
    let (answer, advice) = answers(&result);
    let mut next = advice.to_owned();
    if matches!(result.formed, Some(Coverage::Mixed | Coverage::Unresolved))
        && let Some(g) = result.guide
    {
        next.push_str(" Within this conversion range,");
        match (g.fails_through, g.passes_from) {
            (Some(low), Some(high)) => next.push_str(&format!(
                " all assays fail through {} and all pass from {}. Between these bounds the guide gives no decision.",
                digits(low), digits(high)
            )),
            (Some(low), None) => next.push_str(&format!(
                " all assays fail through {}. Higher conversions need further evidence.",
                digits(low)
            )),
            (None, Some(high)) => next.push_str(&format!(
                " all assays pass from {}. Lower conversions need further evidence.",
                digits(high)
            )),
            (None, None) => next.push_str(" the search found no conversion that settles every assay."),
        }
    }
    let gel = coverage(result.gel);
    let verdict = result.formed.map_or("bounds_only", coverage);
    let within = result
        .within_limit
        .map_or_else(|| "null".to_owned(), |v| string(coverage(v)));
    let guide = result.guide.map_or_else(
        || "null".to_owned(),
        |g| {
            let until = optional(g.fails_through);
            let from = optional(g.passes_from);
            format!(r#"{{"fails_through":{until},"passes_from":{from}}}"#)
        },
    );
    let gain = result.full_branching;
    let threshold = if gain.lo().is_zero() {
        "null".to_owned()
    } else {
        let root = |v: Q| {
            Q::ONE
                .checked_div(v)
                .map(|x| fchem_elements::enclosure::rational_enclosure(x).sqrt())
        };
        limits([root(gain.hi())?.lo(), root(gain.lo())?.hi()])
    };
    let assays = list(recipe.stated.iter().map(|item| {
        format!(
            r#"{{"slot":{},"assay":{},"unit":{},"range":{}}}"#,
            string(&item.slot),
            string(item.kind.name()),
            string(item.kind.unit()),
            interval(item.range)
        )
    }));
    let sites = question
        .groups
        .iter()
        .map(|(k, f)| format!("{}:{f}", string(k)))
        .collect::<Vec<_>>()
        .join(",");
    let excluded: Vec<_> = recipe
        .compiled
        .spec
        .amounts()
        .iter()
        .filter(|(slot, mass)| {
            !mass.is_zero() && !question.groups.contains_key(*slot) && !recipe.is_water(slot)
        })
        .map(|(slot, _)| slot)
        .collect();
    let dose = recipe
        .compiled
        .spec
        .amounts()
        .iter()
        .map(|(slot, mass)| format!("{}:{}", string(slot), string(&digits(*mass))))
        .collect::<Vec<_>>()
        .join(",");
    let water = if recipe.water_g.is_zero() {
        "absent"
    } else {
        "bifunctional-linker"
    };
    let bounds = result.sol.bounds;
    let fraction = limits([bounds.lo(), bounds.hi()]);
    let foil = coverage(result.zero_sol);
    let assumptions = json::strings(&[
        "Equal reactivity and random A-B bonds without loops or side reactions.",
        "Commanded amounts and independent assay intervals. No weighing error.",
        "Conversion refers to the scarcer group family at each composition.",
        "Sol is a mass fraction of the reacting precursors including the full water mass. No correction for gas loss.",
        "A positive gel requires conversion strictly above the gel point. The upper limit on sol is inclusive.",
        "The zero-sol foil assumes complete incorporation. Agreement alone gives no evidence of strength, tack or lifetime.",
    ]);
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.network-formed.v1","answer":{},"verdict":"{}","next":{},"#,
            r#""gel":"{}","gel_conversion":{},"full_branching":{},"conversion":{},"#,
            r#""sol_fraction":{},"sol_max":{},"within_limit":{},"conversion_guide":{},"#,
            r#""zero_sol_foil":{{"sol_fraction":"0","matches":"{}"}},"formulation_id":{},"#,
            r#""basis":{},"amounts":{{{}}},"functionality":{{{}}},"water":"{}","#,
            r#""assays":{},"excluded_slots":{},"assumptions":{}}}"#
        ),
        string(answer),
        verdict,
        string(&next),
        gel,
        threshold,
        interval(gain),
        interval(question.conversion),
        fraction,
        optional(question.limit),
        within,
        guide,
        foil,
        string(&recipe.compiled.spec.id().display()),
        string(&super::basis(&recipe.decl.entry_basis)),
        dose,
        sites,
        water,
        assays,
        json::strings(&excluded),
        assumptions,
    ))
}

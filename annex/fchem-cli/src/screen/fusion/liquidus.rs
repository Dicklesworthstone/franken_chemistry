//! Last melt over constrained mole allocations. The pressure, temperature
//! limits, and energy conventions within each substance must be consistent.

use super::{
    DOMAIN, Request, document, fields, identity, invalid, number, range, request_for, shown,
    substance,
};
use crate::batch;
use crate::envelope::{Outcome, Refused};
use crate::json::{self, Value};
use crate::sources::Sources;
use fchem_elements::Rational;
use fchem_rung_meso::fusion::{
    PhaseData,
    liquidus::{
        Design, Feasibility, Fractions, HeatComparison, Ingredient, Liquid, MAX_COMPONENTS, Solidus,
    },
};
use fchem_rung_network::digits;
use std::collections::BTreeMap;

mod weigh;

pub(crate) const USAGE: &str = "fchem screen liquidus FILE|- --origin computed|measured|calibrated|synthetic --source TEXT [--fractions] [--solidus] [--heat-from START_K] [--batch-g GRAMS]";
const LAYOUT: &str = "Use a liquidus request as in annex/fchem-cli/examples/inputs/four-solids.json. Give whole equal mole portions, a target in K and molar functions or complete cell spectra for each component. For a binary regular liquid see regular-liquid.json and give liquid_interaction_J_mol as [lower, upper].";
const REGULAR: &str = "One strictly convex binary liquid with excess Gibbs energy W x(1-x) per mole, W constant in J/mol over the full range, and separate pure crystals. Other phases, composition-dependent interactions or supercooling can change the result.";
const CELL_LIMIT: &str = "The cells list gives molecules per cell for each finite spectrum. Use complete state inventories on one reference within a substance. Other components use molar functions. The amounts count molecules, never cells.";
const LIMITS: [&str; 4] = [
    "Ideal homogeneous liquid and separate pure crystals at one pressure. Other solid phases, compounds, nonideal mixing and supercooling can change the result.",
    "Use equal mole portions. Intersect each target cap with that ingredient's allowed range and keep the exact total. Sufficient caps work for all supplied bounds. Passing only the necessary caps leaves the target unresolved.",
    "The recipe attains the upper bound on the lowest liquidus. Its possible last crystals refer only to that recipe. A temperature exactly on a boundary does not imply a liquid fraction.",
    "Conditional on supplied phase functions and complete phase lists. No latent heat, rate, lot performance or bulk convergence is inferred.",
];

#[derive(Default)]
pub(crate) struct Reports {
    fractions: bool,
    solidus: bool,
    heat_from_k: Option<Rational>,
    batch_g: Option<Rational>,
}

pub(crate) fn request(args: &[String]) -> Result<(Request<'_>, Reports), Refused> {
    // Recognize switches only at option boundaries. A switch in place of
    // a missing value must fail before opening the source (including stdin).
    let wrong = || {
        Refused::usage(
            "give the file first and each liquidus option at most once",
            format!("Usage: {USAGE}"),
        )
    };
    let mut reports = Reports::default();
    let mut iter = args.iter();
    let mut words = vec![iter.next().ok_or_else(wrong)?];
    while let Some(option) = iter.next() {
        match option.as_str() {
            "--solidus" if !reports.solidus => reports.solidus = true,
            "--fractions" if !reports.fractions => reports.fractions = true,
            batch::OPTION if reports.batch_g.is_none() => {
                reports.batch_g = Some(batch::size(iter.next().ok_or_else(wrong)?)?);
            }
            "--heat-from" if reports.heat_from_k.is_none() => {
                let kelvin = iter.next().and_then(|word| word.strip_suffix('K'))
                    .and_then(|n| n.parse::<Rational>().ok())
                    .ok_or_else(|| Refused::usage(
                        "--heat-from needs an absolute temperature with a K suffix",
                        format!("Give a start on the phase grid below the target, for example --heat-from 210K. Convert °C by adding 273.15. Usage: {USAGE}"),
                    ))?;
                reports.heat_from_k = Some(kelvin);
            }
            "--origin" | "--source" if words.len() < 5 => {
                words.push(option);
                words.push(iter.next().ok_or_else(wrong)?);
            }
            _ => return Err(wrong()),
        }
    }
    Ok((request_for(words, USAGE)?, reports))
}

fn count(v: &Value) -> Result<u32, Refused> {
    if let Value::Number(token) = v
        && let Ok(n) = token.parse::<u32>()
    {
        return Ok(n);
    }
    Err(invalid(
        "give nonnegative integer counts of equal mole portions",
    ))
}

struct Label<'a> {
    smiles: &'a str,
    formula: fchem_formula::Formula,
    min: u32,
    max: u32,
    molecules_per_cell: Option<u32>,
}

struct Input<'a> {
    total: u32,
    target: Rational,
    liquid: Liquid,
    ingredients: Vec<Ingredient<PhaseData>>,
    labels: BTreeMap<String, Label<'a>>,
}

fn read(v: &Value) -> Result<Input<'_>, Refused> {
    let [op, data] = fields(v, ["operation", "inputs"])?;
    if op.as_str() != Some("liquidus") {
        return Err(invalid("expected the liquidus operation"));
    }
    let (n, t, rows, liquid) = if data.get("liquid_interaction_J_mol").is_some() {
        let [n, t, rows, w] = fields(
            data,
            [
                "total_parts",
                "target_K",
                "components",
                "liquid_interaction_J_mol",
            ],
        )?;
        (
            n,
            t,
            rows,
            Liquid::Regular {
                interaction_j_mol: range(w)?,
            },
        )
    } else {
        let [n, t, rows] = fields(data, ["total_parts", "target_K", "components"])?;
        (n, t, rows, Liquid::Ideal)
    };
    let total = count(n)?;
    let target = number(t)?;
    let rows = rows
        .as_array()
        .filter(|v| (2..=MAX_COMPONENTS).contains(&v.len()))
        .ok_or_else(|| invalid("supply 2 to 16 components"))?;
    let mut ingredients = Vec::new();
    let mut labels = BTreeMap::new();
    for row in rows {
        let [name, bounds, data] = fields(row, ["smiles", "parts", "phase_data"])?;
        let Some([lo, hi]) = bounds.as_array() else {
            return Err(invalid(
                "give minimum and maximum allowed parts for each ingredient",
            ));
        };
        let (s, phase_data) = substance(name, data)?;
        let (id, formula) = identity(s)?;
        let (min_parts, max_parts) = (count(lo)?, count(hi)?);
        let molecules_per_cell = match &phase_data {
            PhaseData::Cell(c) => Some(c.molecules_per_cell),
            PhaseData::Molar(_) => None,
        };
        let label = Label {
            smiles: s,
            formula,
            min: min_parts,
            max: max_parts,
            molecules_per_cell,
        };
        if let Some(Label { smiles: first, .. }) = labels.insert(id.clone(), label) {
            return Err(Refused::typed(
                DOMAIN,
                format!("{first:?} and {s:?} identify the same molecule"),
                "Combine amounts of the same molecule and use one consistent set of phase functions.",
            ));
        }
        ingredients.push(Ingredient {
            id,
            min_parts,
            max_parts,
            phase_data,
        });
    }
    Ok(Input {
        total,
        target,
        liquid,
        ingredients,
        labels,
    })
}

const BASIS: &str = "The amounts split the chosen recipe at the target in equal mole portions. The liquid fraction uses the whole feed. Solid amounts include all crystal forms. Mass and heat fractions require additional information.";

fn fraction_fields(input: &Input<'_>, report: &Fractions) -> Result<String, Refused> {
    let f = report.liquid_mole_fraction;
    let state = if f.hi() == Rational::ZERO {
        "solid"
    } else if f.lo() == Rational::ONE {
        "liquid"
    } else if f.lo() > Rational::ZERO && f.hi() < Rational::ONE {
        "partial"
    } else {
        "unresolved"
    };
    let mut amounts = Vec::with_capacity(report.amounts.len());
    for row in &report.amounts {
        let label = input
            .labels
            .get(&row.id)
            .ok_or_else(|| Refused::internal("cannot bind the phase amounts to an ingredient"))?;
        amounts.push(format!(
            r#"{{"smiles":{},"liquid_parts":{},"solid_parts":{}}}"#,
            json::string(label.smiles),
            shown(row.liquid_parts),
            shown(row.solid_parts)
        ));
    }
    Ok(format!(
        r#","fractions":{{"state":"{}","liquid_mole_fraction":{},"amounts":[{}],"basis":{}}}"#,
        state,
        shown(f),
        amounts.join(","),
        json::string(BASIS)
    ))
}
const AT_FIRST_MELT: &str = "First liquid gives the mole fractions within that liquid. At the solidus, any fraction of the whole charge from zero to the reported maximum can be liquid. The span is last melt minus first melt for this recipe. Heating rates and instrument response can shift observed transitions.";

fn solidus_fields(input: &Input<'_>, report: &Solidus) -> Result<String, Refused> {
    let mut composition = Vec::with_capacity(report.first_liquid.len());
    for row in &report.first_liquid {
        let label = input
            .labels
            .get(&row.id)
            .ok_or_else(|| Refused::internal("cannot bind the first liquid to an ingredient"))?;
        composition.push(format!(
            r#"{{"smiles":{},"mole_fraction":{}}}"#,
            json::string(label.smiles),
            shown(row.mole_fraction),
        ));
    }
    Ok(format!(
        concat!(
            r#","solidus":{{"temperature_K":{},"melting_span_K":{},"first_liquid":[{}],"#,
            r#""max_liquid_mole_fraction":{},"basis":{}}}"#
        ),
        shown(report.temperature_k),
        shown(report.melting_span_k),
        composition.join(","),
        shown(report.max_liquid_mole_fraction),
        json::string(AT_FIRST_MELT)
    ))
}

const HEAT_BASIS: &str = "Equilibrium enthalpy rise at fixed pressure from start_K to target_K per mole of the original charge. Gain is pooled minus separate. Pooled already includes the mixing change. Only supplied phase terms count. A common heat contribution omitted from cell spectra cancels in the gain but can change both totals. No contact time or cooling performance follows.";

fn heat_fields(h: &HeatComparison) -> String {
    let comparison = if h.gain_j_mol.lo() > Rational::ZERO {
        "pooled-higher"
    } else if h.gain_j_mol.hi() < Rational::ZERO {
        "separate-higher"
    } else {
        "unresolved"
    };
    format!(
        concat!(
            r#","heating":{{"start_K":"{}","initial_liquid_mole_fraction":{},"final_liquid_mole_fraction":{},"#,
            r#""pooled_J_mol":{},"separate_J_mol":{},"gain_J_mol":{},"mixing_change_J_mol":{},"#,
            r#""comparison":"{}","basis":{}}}"#
        ),
        digits(h.start_k),
        shown(h.initial_liquid_mole_fraction),
        shown(h.final_liquid_mole_fraction),
        shown(h.pooled_j_mol),
        shown(h.separate_j_mol),
        shown(h.gain_j_mol),
        shown(h.mixing_change_j_mol),
        comparison,
        json::string(HEAT_BASIS)
    )
}

fn assess(input: &Input<'_>, reports: Reports) -> Result<(Design, String), Refused> {
    let (total, target, feed) = (input.total, input.target, &input.ingredients);
    let mut fields = String::new();
    let (design, fractions, heat) = if let Some(from) = reports.heat_from_k {
        let run = input
            .liquid
            .heating(total, from, target, feed, reports.solidus)?;
        fields.push_str(&heat_fields(&run.heat));
        if let Some(first) = &run.solidus {
            fields.push_str(&solidus_fields(input, first)?);
        }
        (run.design, Some(run.fractions), Some(run.heat))
    } else if reports.solidus {
        let run = input.liquid.melting_range(total, target, feed)?;
        fields.push_str(&solidus_fields(input, &run.solidus)?);
        (run.design, Some(run.fractions), None)
    } else if reports.fractions {
        let (design, fractions) = input.liquid.design_with_fractions(total, target, feed)?;
        (design, Some(fractions), None)
    } else {
        (input.liquid.design(total, target, feed)?, None, None)
    };
    if let Some(f) = fractions.filter(|_| reports.fractions) {
        fields.push_str(&fraction_fields(input, &f)?);
    }
    if let Some(grams) = reports.batch_g {
        fields.push_str(&weigh::fields(input, &design, grams, heat.as_ref())?);
    }
    Ok((design, fields))
}

pub(crate) fn run(args: &[String], sources: &Sources) -> Outcome {
    let (req, reports) = request(args)?;
    let v = document(&req, sources, LAYOUT)?;
    let input = read(&v).map_err(|mut e| {
        if e.code == "FCHEM-IO-SCHEMA-INVALID" && e.fix != super::cell::LAYOUT {
            e.fix = LAYOUT.to_owned();
        }
        e
    })?;
    let (result, extra) = assess(&input, reports)?;
    let status = match result.at_target {
        Feasibility::Supported => "supported",
        Feasibility::Excluded => "excluded",
        Feasibility::Unresolved => "unresolved",
    };
    let mut rows = Vec::new();
    let mut cells = Vec::new();
    for choice in &result.recipe {
        let label = input
            .labels
            .get(&choice.id)
            .ok_or_else(|| Refused::internal("cannot bind the liquidus allocation to its input"))?;
        if let Some(n) = label.molecules_per_cell {
            cells.push(format!(
                r#"{{"smiles":{},"molecules_per_cell":{}}}"#,
                json::string(label.smiles),
                n
            ));
        }
        rows.push(format!(
            concat!(
                r#"{{"smiles":{},"molecule_id":{},"min_parts":{},"max_parts":{},"parts":{},"#,
                r#""sufficient_cap":{},"necessary_cap":{},"possible_last":{}}}"#
            ),
            json::string(label.smiles),
            json::string(&choice.id),
            label.min,
            label.max,
            choice.parts,
            choice.sufficient_cap,
            choice.necessary_cap,
            json::strings(&choice.possible_last)
        ));
    }
    let mut limits = LIMITS.to_vec();
    let interaction = match input.liquid {
        Liquid::Ideal => String::new(),
        Liquid::Regular { interaction_j_mol } => {
            limits[0] = REGULAR;
            format!(
                r#","liquid_interaction_J_mol":{}"#,
                shown(interaction_j_mol)
            )
        }
    };
    let (schema, inventory) = if cells.is_empty() {
        ("fchem.screen-liquidus.v1", String::new())
    } else {
        limits.push(CELL_LIMIT);
        (
            "fchem.screen-cell-liquidus.v1",
            format!(r#","cells":[{}]"#, cells.join(",")),
        )
    };
    Ok(format!(
        concat!(
            r#"{{"schema":"{}","origin":{},"source":{},"#,
            r#""pressure_Pa":"{}","total_parts":{},"target_K":"{}","at_target":"{}","#,
            r#""best_liquidus_K":{},"recipe_liquidus_K":{},"recipe":[{}]{}{}{},"limits":{}}}"#
        ),
        schema,
        json::string(req.origin),
        json::string(req.source),
        digits(input.ingredients[0].phase_data.pressure_pa()),
        input.total,
        digits(input.target),
        status,
        shown(result.best_liquidus_k),
        shown(result.recipe_liquidus_k),
        rows.join(","),
        inventory,
        interaction,
        extra,
        json::strings(&limits)
    ))
}

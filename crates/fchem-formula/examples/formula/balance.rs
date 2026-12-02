//! In-process JSON adapter for the exact, bounded reaction balancer.

use super::{invalid, json_string};
use fchem_elements::Result;
use fchem_formula::Formula;
use fchem_formula::balance::{
    BalancedReaction, BalancedTerm, MAX_BALANCE_SPECIES, balance_reaction,
};

pub(super) fn evaluate(arguments: &[String]) -> Result<String> {
    let mut separator = None;
    for (index, value) in arguments.iter().enumerate() {
        if value == "--to" {
            if separator.replace(index).is_some() {
                return Err(invalid("--balance requires exactly one --to separator"));
            }
        } else if value.starts_with('-') {
            return Err(invalid(format!(
                "unexpected option {value:?} inside --balance"
            )));
        }
    }
    let separator = separator
        .ok_or_else(|| invalid("--balance requires --to between reactants and products"))?;
    if separator == 0 || separator + 1 == arguments.len() {
        return Err(invalid(
            "--balance requires at least one formula on each side of --to",
        ));
    }
    if arguments.len() - 1 > MAX_BALANCE_SPECIES {
        return Err(invalid(
            "--balance accepts at most 64 total reactant and product formulas",
        ));
    }
    let parse = |values: &[String]| {
        values
            .iter()
            .map(|value| Formula::parse(value))
            .collect::<Result<Vec<_>>>()
    };
    let reactants = parse(&arguments[..separator])?;
    let products = parse(&arguments[separator + 1..])?;
    Ok(render(&balance_reaction(&reactants, &products)?))
}

fn terms(values: &[BalancedTerm]) -> String {
    values
        .iter()
        .map(|term| {
            format!(
                "{{\"formula\":{},\"coefficient\":{}}}",
                json_string(&term.formula().canonical()),
                json_string(&term.coefficient().to_string()),
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn render(balance: &BalancedReaction) -> String {
    let label_count = balance.distinct_isotope_labels();
    let scope = if label_count == 0 {
        "element and charge conservation only"
    } else {
        "element, declared isotope-label and charge conservation only"
    };
    format!(
        "{{\"schema\":\"fchem.balance.v1\",\"ok\":true,\"reactants\":[{}],\"products\":[{}],\"coefficient_basis\":\"strictly positive primitive integers\",\"certificate\":{{\"algorithm\":\"BLAKE3\",\"hash\":{}}},\"scope\":\"{scope}\",\"distinct_net_isotope_labels\":{label_count},\"authority\":\"unadmitted\",\"colour\":null,\"grants\":[],\"limitations\":[\"Conservation does not establish reaction feasibility, thermodynamics, kinetics or molecular identity.\",\"Each side is returned in input order with canonical composition strings; isomers are indistinguishable by composition.\"]}}",
        terms(balance.reactants()),
        terms(balance.products()),
        json_string(&balance.certificate().identity().to_hex()),
    )
}

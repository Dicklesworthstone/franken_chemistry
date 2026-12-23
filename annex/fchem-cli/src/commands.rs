//! The working commands, called where they live. Nothing here calculates.
//!
//! The commands of the annex crates are the `cli` modules of their libraries. Three more are example files under
//! `crates/`, compiled in by path. Every command also builds as an example of its crate, so `cargo run --example` and
//! `fchem` run the same code.

use std::collections::BTreeMap;

use fchem_elements::Rational;
use fchem_formula::{Atom, Formula};

use crate::envelope::{Outcome, Refused};
use crate::json::Value;
use crate::sources::Sources;
use crate::verbs::Run;

use fchem_durability::cli::migrant_film;
use fchem_durability::cli::migrant_ledger;
use fchem_rung_meso::cli::foam_thermal;
use fchem_rung_meso::cli::j0_foam_recharge;
use fchem_rung_meso::cli::j0_thermal;
use fchem_rung_meso::cli::phase_stability;
use fchem_rung_meso::cli::recharge;
use fchem_rung_meso::cli::recharge_history;
use fchem_rung_meso::cli::recipe_foam_recharge;
use fchem_rung_meso::cli::thermal;
use fchem_rung_network::cli::cure_tg;
use fchem_rung_network::cli::j0_network;
use fchem_rung_network::cli::network;

#[allow(dead_code)]
#[path = "../../../crates/fchem-formula/examples/formula.rs"]
mod formula;
#[allow(dead_code)]
#[path = "../../../crates/fchem-formulation/examples/pu.rs"]
mod pu;
#[allow(dead_code)]
#[path = "../../../crates/fchem-formulation/examples/recipe.rs"]
mod recipe;

/// Call a command's `execute` and read its record.
macro_rules! run {
    ($call:expr) => {{
        let done = $call;
        read_record(&done.output, done.exit_code)
    }};
}

/// Turn a command's printed record and exit code into an outcome. The record becomes the payload unchanged.
fn read_record(output: &str, exit_code: u8) -> Outcome {
    let output = output.trim_end();
    let broken =
        |e: String| Refused::internal(format!("a command printed a malformed record: {e}"));
    let mut lines = Vec::new();
    for line in output.lines() {
        lines.push(Value::parse(line).map_err(broken)?);
    }
    let Some(last @ Value::Object(fields)) = lines.last() else {
        return Err(broken("no JSON object".to_owned()));
    };
    let payload = if lines.len() == 1 {
        output.to_owned()
    } else {
        // The migrant ledger prints one line per step.
        format!(
            "{{\"records\":[{}]}}",
            output.lines().collect::<Vec<_>>().join(",")
        )
    };
    if exit_code == 0 {
        return Ok(payload);
    }
    // Most commands put the code beside the reason. The migrant commands put both in a `refusal` object.
    let refusal = match last.get("refusal") {
        Some(nested @ Value::Object(_)) => nested,
        _ => last,
    };
    let code = refusal
        .get("code")
        .or_else(|| refusal.get("refusal"))
        .and_then(Value::as_str)
        .ok_or_else(|| broken("a refusal without a code".to_owned()))?;
    let reason = refusal
        .get("reason")
        .and_then(Value::as_str)
        .unwrap_or(code);
    let actions: Vec<&str> = refusal
        .get("next_actions")
        .and_then(Value::as_array)
        .unwrap_or_default()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let more = lines.len() > 1
        || fields.iter().any(|(key, _)| {
            !matches!(
                key.as_str(),
                "schema" | "ok" | "code" | "refusal" | "reason" | "next_actions"
            )
        });
    let fix = if actions.is_empty() {
        "Run the verb with --help.".to_owned()
    } else {
        actions.join(" ")
    };
    Err(Refused {
        payload: more.then_some(payload),
        ..Refused::typed(code, reason, fix)
    })
}

/// `args` without `--illustrative`, when it is there. That flag selects a command's built-in worked case.
fn illustrative(args: &[String]) -> Option<Vec<String>> {
    let at = args.iter().position(|arg| arg == "--illustrative")?;
    Some([&args[..at], &args[at + 1..]].concat())
}

fn with(first: &str, rest: &[String]) -> Vec<String> {
    std::iter::once(first.to_owned())
        .chain(rest.iter().cloned())
        .collect()
}

pub(crate) fn formula_parse(args: &[String], _sources: &Sources) -> Outcome {
    match args {
        [text] if !text.starts_with("--") => run!(formula::execute(args)),
        _ => Err(Refused::usage(
            "parse takes one formula",
            "Quote it as one argument: fchem formula parse 'CuSO4·5H2O'",
        )),
    }
}

pub(crate) fn formula_reaction(args: &[String], _sources: &Sources) -> Outcome {
    run!(formula::execute(&with("--reaction", args)))
}

pub(crate) fn formula_balance(args: &[String], _sources: &Sources) -> Outcome {
    run!(formula::execute(&with("--balance", args)))
}

pub(crate) fn formulate_pu(args: &[String], _sources: &Sources) -> Outcome {
    run!(pu::execute(args))
}

pub(crate) fn formulate_recipe(args: &[String], sources: &Sources) -> Outcome {
    match args {
        [path] if path != "weighed" => run!(recipe::execute(
            &sources.private(args)?,
            &mut sources.piped()
        )),
        _ => Err(Refused::usage(
            "recipe takes one recipe file",
            "Run `fchem formulate recipe FILE`, or `fchem formulate weighed RECIPE RECORD`.",
        )),
    }
}

pub(crate) fn formulate_weighed(args: &[String], sources: &Sources) -> Outcome {
    if args.len() < 2 {
        return Err(Refused::usage(
            "weighed takes a recipe file and a weighing record",
            "Run `fchem formulate weighed RECIPE RECORD [options]`.",
        ));
    }
    run!(recipe::execute(
        &with("weighed", &sources.private(args)?),
        &mut sources.piped()
    ))
}

pub(crate) fn network(args: &[String], sources: &Sources) -> Outcome {
    match illustrative(args) {
        Some(rest) => run!(j0_network::execute(&rest)),
        None => run!(network::execute(&sources.private(args)?)),
    }
}

pub(crate) fn network_cure_tg(args: &[String], _sources: &Sources) -> Outcome {
    run!(cure_tg::execute(args))
}

pub(crate) fn meso_thermal(args: &[String], _sources: &Sources) -> Outcome {
    run!(thermal::execute(args))
}

pub(crate) fn meso_foam_thermal(args: &[String], sources: &Sources) -> Outcome {
    match illustrative(args) {
        Some(rest) => run!(j0_thermal::execute(&rest)),
        None => run!(foam_thermal::execute(&sources.private(args)?)),
    }
}

pub(crate) fn meso_recharge(args: &[String], _sources: &Sources) -> Outcome {
    run!(recharge::execute(args))
}

pub(crate) fn meso_recharge_history(args: &[String], _sources: &Sources) -> Outcome {
    run!(recharge_history::execute(args))
}

pub(crate) fn meso_foam_recharge(args: &[String], sources: &Sources) -> Outcome {
    match illustrative(args) {
        Some(rest) => run!(j0_foam_recharge::execute(&rest)),
        None => run!(recipe_foam_recharge::execute_with_input(
            &sources.private(args)?,
            &mut sources.piped()
        )),
    }
}

pub(crate) fn meso_phase_stability(args: &[String], _sources: &Sources) -> Outcome {
    let (output, exit_code) = phase_stability::execute(args);
    read_record(&output, exit_code)
}

pub(crate) fn migrate_ledger(args: &[String], sources: &Sources) -> Outcome {
    match args {
        [flag, path] if flag == "--input" && path == "-" => {
            let text = sources
                .text(path)
                .map_err(|e| Refused::internal(format!("standard input: {e}")))?;
            run!(migrant_ledger::execute_document(text))
        }
        _ => run!(migrant_ledger::execute(&sources.private(args)?)),
    }
}

pub(crate) fn migrate_film(args: &[String], sources: &Sources) -> Outcome {
    run!(migrant_film::execute(&sources.private(args)?))
}

/// The command's own `--help` record.
pub(crate) fn help(run: Run) -> Option<String> {
    run(&["--help".to_owned()], &Sources::default()).ok()
}

/// The largest element imbalance and the charge imbalance over signed `terms`, recomputed from the formulas.
///
/// `None` when a formula does not parse or a sum overflows; the envelope then carries no residual rather than a zero.
fn imbalance(terms: &[(Rational, &str)]) -> Option<[f64; 2]> {
    let mut atoms: BTreeMap<Atom, Rational> = BTreeMap::new();
    let mut charge = Rational::ZERO;
    for (coefficient, text) in terms {
        let formula = Formula::parse(text).ok()?;
        let amount = |count: i128| coefficient.checked_mul(Rational::integer(count)).ok();
        for (atom, count) in formula.atoms() {
            let sum = atoms.entry(*atom).or_insert(Rational::ZERO);
            *sum = sum.checked_add(amount(*count)?).ok()?;
        }
        charge = charge.checked_add(amount(formula.charge())?).ok()?;
    }
    let size = |r: Rational| (r.numerator() as f64 / r.denominator() as f64).abs();
    Some([
        atoms.into_values().map(size).fold(0.0, f64::max),
        size(charge),
    ])
}

/// Atom and charge residuals of a balanced equation, from the coefficients in its record.
pub(crate) fn balance_residuals(_args: &[String], payload: &Value) -> Option<[f64; 2]> {
    let mut terms = Vec::new();
    for (side, sign) in [("reactants", "-"), ("products", "")] {
        for term in payload.get(side)?.as_array()? {
            let coefficient = term.get("coefficient")?.as_str()?;
            terms.push((
                format!("{sign}{coefficient}").parse().ok()?,
                term.get("canonical")?.as_str()?,
            ));
        }
    }
    imbalance(&terms)
}

/// Atom and charge residuals of the signed terms on the command line.
pub(crate) fn reaction_residuals(args: &[String], _payload: &Value) -> Option<[f64; 2]> {
    let (pairs, []) = args.as_chunks::<2>() else {
        return None;
    };
    let terms: Option<Vec<_>> = pairs
        .iter()
        .map(|[coefficient, formula]| Some((coefficient.parse().ok()?, formula.as_str())))
        .collect();
    imbalance(&terms?)
}

#![forbid(unsafe_code)]

//! Ordered exposure history from one authored recipe and its conserved initial
//! network/scission inventory. Every event continues the actual physical state.

#[allow(dead_code)]
#[path = "film_history.rs"]
pub(crate) mod history_cli;
// Both programs load the film command, which is a program too.
#[allow(dead_code, clippy::duplicate_mod)]
#[path = "recipe_film_migration.rs"]
pub(crate) mod recipe;

use std::process::ExitCode;

use fchem_elements::Result;
use fchem_rung_meso::film_migration::FilmHistory;
use recipe::bound_pu::design::{self, CliOutcome, strings};

pub struct PreparedRecipeHistory {
    pub initial: recipe::PreparedRecipeFilm,
    pub history: FilmHistory,
    initial_arguments: Vec<String>,
    history_arguments: Vec<String>,
}

fn main() -> ExitCode {
    let outcome = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

pub fn prepare(arguments: &[String]) -> Result<PreparedRecipeHistory> {
    let (initial, boundary) = recipe::prepare_for_history(arguments)?;
    let tail = &arguments[boundary + 1..];
    let actions = history_cli::parse_actions(tail)?;
    let history = history_cli::continue_from_evolution(&initial.evolution, actions)?;
    Ok(PreparedRecipeHistory {
        initial,
        history,
        initial_arguments: arguments[..boundary].to_vec(),
        history_arguments: tail.to_vec(),
    })
}

pub fn report(arguments: &[String], prepared: &PreparedRecipeHistory) -> Result<String> {
    let initial = recipe::report(&prepared.initial_arguments, &prepared.initial)?;
    let initial_film = recipe::film_report(&prepared.initial)?;
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.recipe-film-history.v1","ok":true,"model_status":"Estimated","authority":"unadmitted","admitted":false,"grants":[],"#,
            r#""arguments":{},"initial":{},"history":{},"scope_limits":{}}}"#
        ),
        strings(arguments.iter().map(String::as_str)),
        initial,
        history_cli::report(&prepared.history_arguments, &prepared.history, &initial_film),
        strings([
            "one original recipe, physical batch and network/scission inventory are retained through the complete history",
            "actual nonuniform cell profiles and receiver masses continue across events; no film is rebuilt from the initial recipe",
            "replacement, retirement and introduced external charge remain separate from signed transport transfers and close against the original inventory",
            "each advance uses the initial numerical controls and the history's cumulative work budget, including the initial evolution",
            "temperature, boundary and transport-phase changes require complete sourced declarations; no reaction, continuing scission, swelling, D(T), heating trajectory or service-life law is inferred",
            "all outputs remain Estimated and unadmitted; original uncertainty is retained but not propagated, and local numerical errors are not certified total-error bounds",
        ].into_iter()),
    ))
}

pub fn execute(arguments: &[String]) -> CliOutcome {
    if let Err(error) = design::bounded_arguments(arguments) {
        return design::refused(error);
    }
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return CliOutcome {
            output: help_json(),
            exit_code: 0,
        };
    }
    match prepare(arguments).and_then(|prepared| report(arguments, &prepared)) {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => design::refused(error),
    }
}

pub fn help_json() -> String {
    format!(
        r#"{{"schema":"fchem.recipe-film-history.help.v1","ok":true,"usage":{},"initial_recipe_film_help":{},"history_help":{},"notes":{}}}"#,
        strings([
            "recipe_film_migration declarations, then --history and at least one ordered action",
            "--replace-receiver FACE FRACTION SOURCE; --advance DURATION_S",
            "--change-boundary, --change-conditions and --change-transport use the complete per-species/per-face blocks in history_help",
        ].into_iter()),
        recipe::help_json(),
        history_cli::help_json(),
        strings([
            "The initial recipe is read and evolved once, including --recipe - stdin. Original physical batch, candidate/route identities, excluded-slot accounting and mass supports remain in the top-level initial record.",
            "The --film and --history delimiters are recognized only at option boundaries. Source strings and other values with the same spelling remain values.",
            "Only explicitly charged new receivers introduce mass. Replacing, drying or retiring a receiver never deletes its old mass from the ledger or rebuilds the film.",
            "Every advance retains the initial controls. The existing 128-event and 100000 cumulative-attempt caps include the initial evolution; splitting time does not reset either budget.",
            "The initial optional scission is a declared state sensitivity, not an exposure-time degradation law. History events do not infer continuing chemistry, material-state changes or swelling.",
        ].into_iter()),
    )
}

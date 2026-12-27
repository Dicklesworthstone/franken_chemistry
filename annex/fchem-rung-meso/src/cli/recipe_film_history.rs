//! Ordered exposure history from one authored recipe and its conserved initial
//! network/scission inventory. Every event continues the actual physical state.

use std::process::ExitCode;

use super::bound_pu::design::{self, CliOutcome, strings};
use super::{film_history as history_cli, film_migration as film, recipe_film_migration as recipe};
use crate::domain;
use fchem_elements::{Rational, RationalInterval, Result};
use fchem_rung_meso::film_migration::{
    FilmBoundary, FilmEvent, FilmEvolution, FilmHistory, FilmReservoir,
};
use fchem_rung_network::digits;

pub struct PreparedRecipeHistory {
    pub initial: recipe::PreparedRecipeFilm,
    pub history: FilmHistory,
    initial_arguments: Vec<String>,
    history_arguments: Vec<String>,
}

pub fn main() -> ExitCode {
    let outcome = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

fn finish_history(
    arguments: &[String],
    initial: recipe::PreparedRecipeFilm,
    tail: film::HistoryTail,
) -> Result<PreparedRecipeHistory> {
    let history = history_cli::continue_from_evolution(&initial.evolution, tail.actions)?;
    Ok(PreparedRecipeHistory {
        initial,
        history,
        initial_arguments: arguments[..tail.boundary].to_vec(),
        history_arguments: arguments[tail.boundary + 1..].to_vec(),
    })
}

pub fn prepare(arguments: &[String]) -> Result<PreparedRecipeHistory> {
    let (initial, tail) =
        recipe::prepare_with_history(arguments, film::HistoryDelimiter::Required)?;
    let tail = tail.ok_or_else(|| design::missing("--history with ordered actions"))?;
    finish_history(arguments, initial, tail)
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

/// What `fchem migrate recipe-history` runs: the film alone, or the film and what happens to it after `--history`.
/// The two programs take any film. This also asks about values that a wrong unit explains better.
pub fn follow(arguments: &[String]) -> CliOutcome {
    let help = arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h");
    if help || design::bounded_arguments(arguments).is_err() {
        return execute(arguments);
    }
    let answer = recipe::prepare_with_history(arguments, film::HistoryDelimiter::Optional)
        .and_then(|(initial, tail)| match tail {
            Some(tail) => {
                let prepared = finish_history(arguments, initial, tail)?;
                in_si_units(&prepared.initial.evolution, prepared.history.events())?;
                report(arguments, &prepared)
            }
            None => {
                in_si_units(&initial.evolution, &[])?;
                recipe::report(arguments, &initial)
            }
        });
    match answer {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => design::refused(error),
    }
}

fn in_si_units(film: &FilmEvolution, events: &[FilmEvent]) -> Result<()> {
    let problem = film.problem();
    let geometry = problem.geometry();
    let area = geometry.area_m2();
    super::recipe_network_migration::in_si_units(
        geometry.temperature_k(),
        area,
        geometry.thickness_m(),
        problem.inventory().film_mass_kg(),
    )?;
    for species in problem.species() {
        let selected = species.selection();
        for boundary in [&selected.substrate, &selected.top] {
            in_cubic_metres(species.id(), area, boundary)?;
        }
    }
    for event in events {
        match event {
            FilmEvent::BoundaryChange(change) => {
                for (id, boundary) in change.boundaries() {
                    in_cubic_metres(id, area, boundary)?;
                }
            }
            FilmEvent::ConditionsChange(change) => {
                let flag = if change.transport().is_some() {
                    "--change-transport"
                } else {
                    "--change-conditions"
                };
                super::in_kelvin(flag, RationalInterval::point(change.temperature_k()))?;
            }
            FilmEvent::Advance(_) | FilmEvent::ReceiverReplacement(_) => {}
        }
    }
    Ok(())
}

/// Ask when something that touches the film, such as a cloth, would be more than 1 m thick on it. Its volume is then most
/// often in mL or L. Read as m³, 100 mL would take up everything that ever arrives. Air and liquids can be that deep.
fn in_cubic_metres(id: &str, area: Rational, boundary: &FilmBoundary) -> Result<()> {
    let FilmBoundary::Partition {
        reservoir: FilmReservoir::Substrate | FilmReservoir::Surface | FilmReservoir::Counterface,
        volume_m3,
        ..
    } = boundary
    else {
        return Ok(());
    };
    if *volume_m3 <= area {
        return Ok(());
    }
    let typed = digits(*volume_m3);
    let litres = digits(volume_m3.checked_div(Rational::integer(1000))?);
    let millilitres = digits(volume_m3.checked_div(Rational::integer(1_000_000))?);
    Err(domain(
        format!(
            "--reservoir {id}: {typed} m³ on {} m² of film would be more than 1 m thick, and this command takes a \
             substrate, surface or counterface up to 1 m",
            digits(area)
        ),
        &format!(
            "Give the volume in m³. {typed} mL is {millilitres} m³, and {typed} L is {litres} m³. Something that deep is an \
             external-medium, and a --sink takes up all that arrives."
        ),
    ))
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

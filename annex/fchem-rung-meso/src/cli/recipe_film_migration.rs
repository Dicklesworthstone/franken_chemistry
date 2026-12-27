//! An authored recipe, retained network/scission inventory and selected finite
//! film share one source of masses. No inventory is copied through JSON or
//! reconstructed from the transport flags.

use std::process::ExitCode;

use super::bound_pu::design::{self, CliOutcome, strings};
use super::{film_migration as film, network_migration as workflow};
use fchem_elements::Result;
use fchem_rung_meso::film_migration::{FilmEvolution, solver::TimeControl};

pub struct PreparedRecipeFilm {
    pub inventory: workflow::PreparedInventory,
    pub evolution: FilmEvolution,
    pub control: TimeControl,
    recipe_arguments: Vec<String>,
    film_arguments: Vec<String>,
}

pub fn main() -> ExitCode {
    let outcome = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

pub fn prepare(arguments: &[String]) -> Result<PreparedRecipeFilm> {
    prepare_with_history(arguments, film::HistoryDelimiter::Forbidden).map(|(prepared, _)| prepared)
}

/// Return the same initial recipe/film calculation together with the location
/// of its ordered history tail. Recipe input (including stdin) is read once.
pub fn prepare_for_history(arguments: &[String]) -> Result<(PreparedRecipeFilm, usize)> {
    let (prepared, tail) = prepare_with_history(arguments, film::HistoryDelimiter::Required)?;
    let tail = tail.ok_or_else(|| design::missing("--history with ordered actions"))?;
    Ok((prepared, tail.boundary))
}

/// Prepare the recipe/film once and recognize `--history` only at an option
/// boundary according to `history`.
pub(super) fn prepare_with_history(
    arguments: &[String],
    history: film::HistoryDelimiter,
) -> Result<(PreparedRecipeFilm, Option<film::HistoryTail>)> {
    let (inventory, film_boundary, options) =
        workflow::prepare_inventory_for_film(arguments, |tail| {
            film::parse_recipe_options(tail, history)
        })?;
    let film_tail = &arguments[film_boundary + 1..];
    let declared_bin_ids = inventory.declared_bin_ids();
    let (evolution, control, history_tail) =
        film::prepare_recipe(options, inventory.bridge.inventory(), &declared_bin_ids)?;
    let film_end = history_tail
        .as_ref()
        .map_or(film_tail.len(), |tail| tail.boundary);
    Ok((
        PreparedRecipeFilm {
            inventory,
            evolution,
            control,
            recipe_arguments: arguments[..film_boundary].to_vec(),
            film_arguments: film_tail[..film_end].to_vec(),
        },
        history_tail.map(|tail| film::HistoryTail {
            boundary: film_boundary + 1 + tail.boundary,
            actions: tail.actions,
        }),
    ))
}

/// The existing finite-film schema, projected from the already evolved state.
/// Callers can retain that schema inside a larger report without parsing JSON
/// or rebuilding the original recipe, inventory or numerical evolution.
pub fn film_report(prepared: &PreparedRecipeFilm) -> Result<String> {
    film::report(
        &prepared.film_arguments,
        &prepared.evolution,
        &prepared.control,
    )
}

pub fn report(arguments: &[String], prepared: &PreparedRecipeFilm) -> Result<String> {
    let problem = prepared.evolution.problem();
    let density = super::recipe_network_migration::film_density(
        problem.inventory().film_mass_kg(),
        problem.geometry().area_m2(),
        problem.geometry().thickness_m(),
    )?;
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.recipe-film-migration.v1","ok":true,"model_status":"Estimated","authority":"unadmitted","admitted":false,"grants":[],"#,
            r#""arguments":{},"recipe_inventory":{},"film_transport":{},"film_density":{},"scope_limits":{}}}"#
        ),
        strings(arguments.iter().map(String::as_str)),
        workflow::inventory_report(&prepared.recipe_arguments, &prepared.inventory)?,
        film_report(prepared)?,
        super::migration_input::rational(density, "kg/m^3"),
        strings([
            "initial film inventory is derived once from the actual recipe, original network and optional scission, with excluded-slot accounting retained",
            "uniform bulk mass and D are explicitly selected inside each original support and the common chemical-sol total; unselected uncertainty is retained, not propagated",
            "external-only sources begin outside the film with explicit face charges; they never replace the recipe's initial mass",
            "constant sourced mutual D and positive Gamma, declared nonreacting bins, fixed geometry and passive face boundaries; no coupled chemistry or swelling inferred",
            "numerical local-error and conservation diagnostics are not certified total-error bounds, evidence of physical validity, tack predictions or service-life claims",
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
        r#"{{"schema":"fchem.recipe-film-migration.help.v1","ok":true,"usage":{},"recipe_inventory_help":{},"finite_film_help":{},"notes":{}}}"#,
        strings([
            "recipe/network/mobile declarations, --bound-pu --recipe FILE and binding options, then --film and finite-film declarations",
            "before --bound-pu: --film-basis retained-batch|dried-batch SOURCE (with --evaporated SLOT SOURCE for dried-batch) --inventory-source SOURCE, network/conversion/optional-scission flags and complete mobile-bin declarations",
            "after --film: geometry, --select, --stable-gamma, both boundaries per bin, --time-s and --time-control",
        ].into_iter()),
        workflow::help_json(),
        film::help_json(),
        strings([
            "The inventory section accepts the network and mobile-bin flags shown in recipe_inventory_help. Its analytic sink flags (--model, --point, --face, --experiment-source and --max-fourier-number) do not apply.",
            "All geometry and finite transport flags belong after --film. Initial film mass, chemical-sol total, --bin and --inventory-source cannot be reauthored in that section.",
            "Only new external-only sources use --external-bin, --diffusion-semantics, --bin-support and --bin-assumption after --film. All recipe-bin IDs remain reserved, including exactly absent bins.",
            "Every nonzero-support inventory bin requires an explicit --select and --stable-gamma plus substrate and top boundaries, even when its selected mass is zero. Exactly absent network-sol bins retain their original assignment but need no transport selection.",
            "Source values equal to --film remain source values; the delimiter is recognized only at a recipe-option boundary.",
            "The film starts with the entire recipe batch, or with dried-batch without the ingredients that --evaporated names; subsequent finite transport can move declared mobile bins to explicit reservoirs. No initial gas loss or other drying is inferred.",
            "The file recipe is read once; use --recipe - for bounded UTF-8 stdin. All results are Estimated and unadmitted.",
        ].into_iter()),
    )
}

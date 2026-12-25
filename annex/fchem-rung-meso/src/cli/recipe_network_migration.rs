//! From a paint recipe to its cured network, and how much of what stayed unbound leaves the film through one face.

use std::process::ExitCode;

pub use super::bound_pu;
use super::bound_pu::design::{self, CliOutcome};
use super::network_migration as workflow;
use fchem_elements::{Rational, RationalInterval, Result};
use fchem_rung_network::digits;
pub use workflow::PreparedMigration;

use crate::domain;

pub fn main() -> ExitCode {
    let outcome = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

pub fn execute(arguments: &[String]) -> CliOutcome {
    if let Err(error) = design::bounded_arguments(arguments) {
        return design::refused(error);
    }
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return CliOutcome {
            output: workflow::help_json(),
            exit_code: 0,
        };
    }
    match prepare(arguments).and_then(|prepared| workflow::report(arguments, &prepared)) {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => design::refused(error),
    }
}

pub fn prepare(arguments: &[String]) -> Result<PreparedMigration> {
    let prepared = workflow::prepare(arguments)?;
    let film = prepared.result.experiment();
    in_si_units(
        film.temperature_k(),
        film.area_m2(),
        film.thickness_m(),
        prepared.bridge.inventory().film_mass_kg(),
    )?;
    Ok(prepared)
}

/// Density of the film in kg/m³, if the whole batch is in it. What evaporates makes the true one lower.
pub(super) fn film_density(
    batch_kg: Rational,
    area: Rational,
    thickness: Rational,
) -> Result<Rational> {
    batch_kg.checked_div(area.checked_mul(thickness)?)
}

/// Ask when the film would be lighter than any solid coating or denser than any metal. The batch, the area and the
/// thickness each have a unit that is easy to mistake. Read as metres, 50 µm would make a film that lets almost nothing
/// out, and the answer would look like a coating that holds everything back.
pub(super) fn in_si_units(
    temperature: Rational,
    area: Rational,
    thickness: Rational,
    batch_kg: Rational,
) -> Result<()> {
    super::in_kelvin("--temperature-k", RationalInterval::point(temperature))?;
    let density = film_density(batch_kg, area, thickness)?;
    if density < Rational::integer(10) || density > Rational::integer(25_000) {
        let metres = |of: i128| thickness.checked_div(Rational::integer(of)).map(digits);
        let typed = digits(thickness);
        let batch_g = batch_kg.checked_mul(Rational::integer(1000))?;
        // Three digits, without an exponent.
        let shown = density.numerator() as f64 / density.denominator() as f64;
        let shown: f64 = format!("{shown:.2e}").parse().unwrap_or(shown);
        return Err(domain(
            format!(
                "--batch-g, --area-m2 and --thickness-m do not fit together: {} kg in {} m² × {typed} m would have \
                 {shown} kg/m³, and this command takes films from 10 to 25000 kg/m³",
                digits(batch_kg),
                digits(area),
            ),
            &format!(
                "Give the batch in grams, the area in m² and the thickness in metres. {} kg is {} g, {typed} µm is {} m, and \
                 {typed} mm is {} m.",
                digits(batch_g),
                digits(batch_g.checked_mul(Rational::integer(1000))?),
                metres(1_000_000)?,
                metres(1000)?,
            ),
        ));
    }
    Ok(())
}

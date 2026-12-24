//! From a paint recipe to its cured network, and how much of what stayed unbound leaves the film through one face.

pub use super::bound_pu;
#[allow(dead_code)]
#[path = "../../../support/migration.rs"]
mod migration_input;
use fchem_rung_network::cli::network_input;
#[allow(dead_code)]
#[path = "../../../support/network_migration.rs"]
mod workflow;

use std::process::ExitCode;

use bound_pu::design::{self, CliOutcome};
use fchem_elements::{Rational, RationalInterval, Result};
use fchem_rung_network::digits;
pub use workflow::PreparedMigration;

use crate::domain;
use crate::migration::SinkExperiment;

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
    in_si_units(
        prepared.result.experiment(),
        prepared.bridge.inventory().film_mass_kg(),
    )?;
    Ok(prepared)
}

/// Ask when the film would be lighter than any solid coating or denser than any metal. The batch, the area and the
/// thickness each have a unit that is easy to mistake. Read as metres, 50 µm would make a film that lets almost nothing
/// out, and the answer would look like a coating that holds everything back.
fn in_si_units(film: &SinkExperiment, batch_kg: Rational) -> Result<()> {
    let temperature = RationalInterval::point(film.temperature_k());
    super::in_kelvin("--temperature-k", temperature)?;
    let (area, thickness) = (film.area_m2(), film.thickness_m());
    let density = batch_kg.checked_div(area.checked_mul(thickness)?)?;
    if density < Rational::integer(10) || density > Rational::integer(25_000) {
        let metres = |of: i128| thickness.checked_div(Rational::integer(of)).map(digits);
        let typed = digits(thickness);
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
                "Give the batch in grams, the area in m² and the thickness in metres. {typed} µm is {} m, and {typed} mm is \
                 {} m.",
                metres(1_000_000)?,
                metres(1000)?,
            ),
        ));
    }
    Ok(())
}

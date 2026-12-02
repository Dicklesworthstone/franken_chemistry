#![forbid(unsafe_code)]

//! Illustrative plan §31.6 PCM foam, compiled entirely in process with exact inputs.

#[allow(dead_code)]
#[path = "visco_pcm_b/fixture.rs"]
pub(crate) mod fixture;
#[allow(dead_code)]
#[path = "foam.rs"]
pub(crate) mod foam;

use std::collections::BTreeSet;
use std::process::ExitCode;

use fchem_elements::Result;
use fixture::{FoamSettings, Specifications};
use foam::bound_pu::design::{self, CliOutcome, invalid, take};

fn main() -> ExitCode {
    let outcome = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

pub(crate) fn parse(arguments: &[String]) -> Result<FoamSettings> {
    design::bounded_arguments(arguments)?;
    let mut settings = FoamSettings::default();
    let mut seen = BTreeSet::new();
    let mut cursor = 0;
    while cursor < arguments.len() {
        let flag = arguments[cursor].as_str();
        cursor += 1;
        fixture::unique(&mut seen, flag)?;
        match flag {
            "--specs" => {
                settings.specs = Specifications::parse(&take(arguments, &mut cursor, 1, flag)?[0])?;
            }
            "--retained-co2" => {
                settings.retained_co2 = fixture::interval(arguments, &mut cursor, flag)?
            }
            "--point" => settings.point = Some(fixture::pair(arguments, &mut cursor, flag)?),
            _ => {
                return Err(invalid(format!(
                    "unknown illustrative foam option {flag:?}; use --help"
                )));
            }
        }
    }
    Ok(settings)
}

pub fn execute(arguments: &[String]) -> CliOutcome {
    if let Err(error) = design::bounded_arguments(arguments) {
        return design::refused(error);
    }
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return CliOutcome {
            output: concat!(
                r#"{"schema":"fchem.visco-pcm-b.help.v1","ok":true,"scope":"illustrative plan §31.6 exact recipe and PCM foam","#,
                r#""options":["--specs nominal|ranged","--retained-co2 VALUE [HIGH]","--point ESCAPED_CO2_G CORE_SHARE"],"#,
                r#""defaults":{"specs":"nominal","retained_co2":"0","point":null},"#,
                r#""notes":["All material references and conditions are illustrative.","The exact commanded pMDI dose stays fixed when specifications widen.","One fchem.foam.v1 record is produced; no measured DSC budget or admission grant is invented."]}"#,
            ).to_owned(),
            exit_code: 0,
        };
    }
    match parse(arguments).and_then(|settings| fixture::build()?.compile(&settings)) {
        Ok(compiled) => CliOutcome {
            output: compiled.output,
            exit_code: 0,
        },
        Err(error) => design::refused(error),
    }
}

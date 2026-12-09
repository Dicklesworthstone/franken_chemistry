#![forbid(unsafe_code)]
//! User-authored thermochemistry queries with explicit unadmitted claims (FW-52.05/.10).
#[path = "../../examples/support/condensed_runner.rs"]
pub mod condensed_runner;
#[path = "../../examples/support/cure.rs"]
pub mod cure;
#[path = "../../examples/support/custom_mech.rs"]
pub mod custom_mech;
#[path = "../../examples/support/kinetics_analysis.rs"]
pub mod kinetics_analysis;
#[path = "../../examples/support/kinetics_sensitivity.rs"]
pub mod kinetics_sensitivity;
#[path = "../../examples/support/lab/mod.rs"]
pub mod lab;
#[path = "../../examples/support/liquid_equilibrium.rs"]
pub mod liquid_equilibrium;
#[path = "../../examples/support/liquid_mix.rs"]
pub mod liquid_mix;
#[path = "../../examples/support/liquid_vle.rs"]
pub mod liquid_vle;
#[path = "../../examples/support/mechanism_scaling.rs"]
pub mod mechanism_scaling;
#[path = "../../examples/support/mini_json.rs"]
pub mod mini_json;
#[path = "../../examples/support/oregonator.rs"]
pub mod oregonator;
#[path = "../../examples/support/phase_flash.rs"]
pub mod phase_flash;
#[path = "../../examples/support/phase_path.rs"]
pub mod phase_path;
#[path = "../../examples/support/titration.rs"]
pub mod titration;

use lab::{
    LabError,
    budget::Budget,
    cli::{Action, Format},
    engine, output,
};
use std::io::Write;
use std::path::{Component, Path};

fn write_svg(path: &str, svg: &str) -> Result<(), LabError> {
    let destination = Path::new(path);
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let canonical_parent = parent.canonicalize().map_err(|e| {
        LabError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            e.to_string(),
            "Choose an existing writable output directory.",
            1,
        )
    })?;
    if destination
        .components()
        .chain(canonical_parent.components())
        .any(|component| matches!(component,Component::Normal(name) if name=="chemdb"))
    {
        return Err(LabError::new(
            "FCHEM-DATA-COMPUTED-IN-CORPUS",
            "computed flux output cannot enter chemdb",
            "Write the analysis to a separate results directory.",
            2,
        ));
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(|e| {
            LabError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                e.to_string(),
                "Choose a new output filename; existing files are preserved.",
                1,
            )
        })?;
    file.write_all(svg.as_bytes()).map_err(|e| {
        LabError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            e.to_string(),
            "Check available storage; an incomplete output file may remain.",
            1,
        )
    })
}

fn run(args: Vec<String>) -> i32 {
    let parsed = lab::cli::parse(&args);
    match &parsed {
        Ok(Action::Help) => {
            println!("{}", output::help_json());
            return 0;
        }
        Ok(Action::Schema) => {
            println!("{}", output::SCHEMA);
            return 0;
        }
        _ => {}
    }
    if env!("FCHEM_BUILD_GIT_REV") == "unavailable" {
        eprintln!(
            "Build source revision unavailable: build from a Git checkout or set FCHEM_GIT_REV to the exact source commit (with -dirty when appropriate)."
        );
        return 1;
    }
    let wall_s = match &parsed {
        Ok(Action::Run(r)) => r.wall_s,
        _ => 240,
    };
    let budget = match Budget::new(wall_s) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{}: {}", e.code, e.what);
            return e.exit;
        }
    };
    let request = match parsed {
        Ok(Action::Run(r)) => Ok(r),
        Err(e) => Err(e),
        _ => unreachable!(),
    };
    let mut inputs = output::digest(args.join("\0").as_bytes());
    let result = match &request {
        Err(e) => Err(e.clone()),
        Ok(r) if r.spec.is_some() => lab::spec::prepare(r).and_then(|prepared| {
            inputs = prepared.input_digest(r);
            let record = prepared.run(&budget)?;
            budget.check()?;
            Ok(record)
        }),
        Ok(r) => engine::load(r).and_then(|loaded| {
            inputs = output::digest(
                r.canonical(
                    &loaded.digest,
                    &engine::solver_controls_json(r, loaded.maximum_temperature_k),
                )
                .as_bytes(),
            );
            let record = if r.command == "reactor" {
                engine::reactor(r, &loaded, &budget)
            } else {
                engine::equilibrate(r, &loaded, &budget)
            }?;
            if let Some(path) = &r.flux_svg {
                budget.check()?;
                write_svg(
                    path,
                    record
                        .svg
                        .as_deref()
                        .ok_or_else(|| LabError::usage("no flux graph is available"))?,
                )?;
            }
            budget.check()?;
            Ok(record)
        }),
    };
    let json = output::envelope(request.as_ref().ok(), &args, &inputs, &budget, &result);
    match request.as_ref().map(|r| r.format).unwrap_or(Format::Json) {
        Format::Json => println!("{json}"),
        Format::Table => {
            println!("FrankenChemistry / r003 thermochemistry probe");
            println!(
                "Claim: {} | admitted: false | grants: none",
                if result.is_ok() {
                    "Estimated"
                } else {
                    "Refused"
                }
            );
            println!("Inputs: {inputs}\n");
            match &result {
                Ok(record) => {
                    for (label, value) in &record.rows {
                        println!("{label:<42} {value}");
                    }
                    println!(
                        "\nNumerical diagnostics only. No calibrated confidence interval or service-life claim."
                    );
                    println!(
                        "Use --format json for complete model inputs, resolved states and numerical diagnostics."
                    );
                }
                Err(e) => println!("{}\n{}\nRepair: {}", e.code, e.what, e.fix),
            }
        }
    }
    match result {
        Ok(_) => 0,
        Err(e) => e.exit,
    }
}

fn main() {
    let args = match std::env::args_os()
        .skip(1)
        .map(|s| s.into_string())
        .collect::<Result<Vec<_>, _>>()
    {
        Ok(a) => a,
        Err(_) => {
            eprintln!("arguments must be UTF-8");
            std::process::exit(1);
        }
    };
    std::process::exit(run(args));
}

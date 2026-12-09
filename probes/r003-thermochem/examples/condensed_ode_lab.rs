#![forbid(unsafe_code)]
//! FW-52.07 condensed-phase probe, benchmark C (aqueous equilibrium).
//!
//! From probes/r003-thermochem run:
//! cargo run --locked --example condensed_ode_lab -- titration --acid phosphate --json
//! Supply a comma-separated list with --base-ml for specific points. The default grid
//! uses eighth-equivalent steps to half an equivalent beyond full neutralization.

#[path = "support/mini_json.rs"]
mod mini_json;
#[path = "support/titration.rs"]
mod titration;

use mini_json::json_escape;
use std::{env, process::ExitCode};
use titration::{Acid, PKW, Refusal, titrate};

const USAGE: &str = "condensed_ode_lab titration [--acid acetate|carbonate|phosphate] [--acid-m MOL/L] [--acid-ml ML] [--base-m MOL/L] [--base-ml ML[,ML...]] [--json]";

struct Experiment {
    acid: Acid,
    acid_m: f64,
    acid_ml: f64,
    base_m: f64,
    volumes: Vec<f64>,
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<Experiment, String> {
    if args.next().as_deref() != Some("titration") {
        return Err(USAGE.into());
    }
    let mut run = Experiment {
        acid: Acid::Phosphoric,
        acid_m: 0.01,
        acid_ml: 25.0,
        base_m: 0.01,
        volumes: Vec::new(),
    };
    fn number(s: &str) -> Result<f64, String> {
        s.parse::<f64>()
            .ok()
            .filter(|v| v.is_finite() && *v >= 0.0)
            .ok_or_else(|| format!("Expected a finite nonnegative quantity, got {s:?}."))
    }
    while let Some(flag) = args.next() {
        if flag == "--json" {
            continue;
        }
        let arg = args
            .next()
            .ok_or_else(|| format!("Missing value for {flag}."))?;
        match flag.as_str() {
            "--acid" => {
                run.acid = match arg.as_str() {
                    "acetate" => Acid::Acetic,
                    "carbonate" => Acid::Carbonic,
                    "phosphate" => Acid::Phosphoric,
                    _ => return Err(format!("Unknown acid family {arg:?}. {USAGE}")),
                }
            }
            "--acid-m" => run.acid_m = number(&arg)?,
            "--base-m" => run.base_m = number(&arg)?,
            "--acid-ml" => run.acid_ml = number(&arg)?,
            "--base-ml" => run
                .volumes
                .extend(arg.split(',').map(number).collect::<Result<Vec<_>, _>>()?),
            _ => return Err(format!("Unknown option {flag:?}. {USAGE}")),
        }
    }
    if run.acid_ml == 0.0 {
        return Err("The acid-solution volume must be positive.".into());
    }
    if run.volumes.is_empty() {
        let eq_ml = run.acid_m / run.base_m * run.acid_ml;
        if !eq_ml.is_finite() || eq_ml <= 0.0 {
            return Err(
                "Specify --base-ml for stocks without a finite, positive equivalence volume."
                    .into(),
            );
        }
        let last = run.acid.pka().len() * 8 + 4;
        run.volumes = (0..=last).map(|i| eq_ml * (i as f64 / 8.0)).collect();
        if !run.volumes[last].is_finite() {
            return Err("The volume sweep overflows. Specify --base-ml.".into());
        }
    }
    Ok(run)
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.iter().any(|x| x == "--help" || x == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let json = args.iter().any(|x| x == "--json");
    let run = match parse(args.into_iter()) {
        Ok(run) => run,
        Err(message) => {
            if json {
                println!(
                    "{{\"status\":\"input_error\",\"message\":{}}}",
                    json_escape(&message)
                );
            } else {
                eprintln!("{message}");
            }
            return ExitCode::from(2);
        }
    };
    if !json {
        println!("Estimated • 25 °C • closed, ideal aqueous solution • NaOH titrant");
        println!("base mL\tpH\tI (mol/L)\tcharge residual (mol/L)");
    }
    let mut failed = false;
    for base_ml in &run.volumes {
        match titrate(run.acid, run.acid_m, run.acid_ml, run.base_m, *base_ml) {
            Ok(p) if json => {
                let species = run
                    .acid
                    .species()
                    .iter()
                    .zip(p.acid_species_m)
                    .map(|(name, m)| format!("{}:{m}", json_escape(name)))
                    .collect::<Vec<_>>()
                    .join(",");
                println!(
                    concat!(
                        "{{\"status\":\"ok\",\"claim\":\"Estimated\",\"admitted\":false,\"grants\":[],\"writes_to_chemdb\":false,",
                        "\"model\":\"ideal aqueous, closed system, additive volumes\",\"temperature_k\":298.15,\"pkw\":{},\"pka\":{:?},",
                        "\"acid_stock_m\":{},\"acid_ml\":{},\"naoh_stock_m\":{},\"base_ml\":{},\"ph\":{},",
                        "\"hydrogen_m\":{},\"hydroxide_m\":{},\"sodium_m\":{},\"species_m\":{{{}}},\"ionic_strength_m\":{},\"charge_residual_m\":{}}}"
                    ),
                    PKW,
                    run.acid.pka(),
                    run.acid_m,
                    run.acid_ml,
                    run.base_m,
                    base_ml,
                    p.ph,
                    p.hydrogen_m,
                    p.hydroxide_m,
                    p.sodium_m,
                    species,
                    p.ionic_strength_m,
                    p.residual_m
                );
            }
            Ok(p) => println!(
                "{base_ml:.5}\t{:.6}\t{:.6}\t{:.2e}",
                p.ph, p.ionic_strength_m, p.residual_m
            ),
            Err(e) => {
                failed = true;
                let code = match e {
                    Refusal::IonicStrength | Refusal::OutsideBracket => "FCHEM-CLM-OUT-OF-REGIME",
                    Refusal::InvalidMixture => "FCHEM-CLM-OUT-OF-REGIME",
                    Refusal::ChargeBalance => "FCHEM-RUNG-OUT-OF-DOMAIN",
                };
                if json {
                    println!(
                        "{{\"status\":\"refused\",\"base_ml\":{base_ml},\"code\":\"{code}\",\"message\":{}}}",
                        json_escape(e.message())
                    );
                } else {
                    println!("{base_ml:.5}\t{code}\t{}", e.message());
                }
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

//! Synthetic heating scan. The command never produces a measured material record.

use super::bound_pu::design::{self, CliOutcome, string, strings};
use crate::dsc::{Direction, Reading, Scan, ScanError};
use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::basis::pcm_budget::trace::DscTail;
use std::collections::BTreeMap;
use std::process::ExitCode;

pub const USAGE: &str = "gf02a heating --pcm-fraction W --mass-mg M --area-mm2 A --rate-k-min B --through-k T --lag-s L --gain G";
const FLAGS: [&str; 7] = [
    "--pcm-fraction",
    "--mass-mg",
    "--area-mm2",
    "--rate-k-min",
    "--through-k",
    "--lag-s",
    "--gain",
];

fn invalid(reason: impl Into<String>) -> ScanError {
    ScanError::new("FCHEM-IO-SCHEMA-INVALID", reason, USAGE)
}

fn parse(args: &[String]) -> Result<Scan, ScanError> {
    design::bounded_arguments(args).map_err(|e| invalid(e.reason))?;
    for word in args {
        if word.starts_with("--") && !FLAGS.contains(&word.as_str()) {
            return Err(invalid(format!("unknown option {word:?}")));
        }
    }
    let [model, branch, rest @ ..] = args else {
        return Err(invalid("Specify the synthetic coupon and scan direction."));
    };
    if model != "gf02a" {
        return Err(invalid(format!("Unknown coupon {model:?}. Use gf02a.")));
    }
    let direction = match branch.as_str() {
        "heating" => Direction::Heating,
        "cooling" => Direction::Cooling,
        _ => {
            return Err(invalid(format!(
                "Unknown direction {branch:?}. Specify heating or cooling."
            )));
        }
    };
    let mut values = BTreeMap::new();
    for pair in rest.chunks(2) {
        let [flag, word] = pair else {
            return Err(invalid(format!("Missing value for {}.", pair[0])));
        };
        if !FLAGS.contains(&flag.as_str()) {
            return Err(invalid(format!("Unknown scan argument {flag:?}.")));
        }
        let value = word.parse::<R>().map_err(|_| {
            invalid(format!(
                "{flag} needs a number in the named units. Cannot read {word:?}."
            ))
        })?;
        if values.insert(flag.as_str(), value).is_some() {
            return Err(invalid(format!("Specify {flag} once.")));
        }
    }
    let get = |key: &str| {
        values.get(key).copied().ok_or_else(|| {
            ScanError::new(
                "FCHEM-ID-MISSING-AXIS",
                format!("The scan requires {key}."),
                USAGE,
            )
        })
    };
    Ok(Scan {
        direction,
        pcm_fraction: get("--pcm-fraction")?,
        mass_mg: get("--mass-mg")?,
        area_mm2: get("--area-mm2")?,
        rate_k_min: get("--rate-k-min")?,
        through_k: get("--through-k")?,
        lag_s: get("--lag-s")?,
        gain: get("--gain")?,
    })
}

fn exact(v: I) -> String {
    format!(r#"["{}","{}"]"#, v.lo(), v.hi())
}

/// Human-readable outward display for nonnegative intervals. Raw values remain rational.
fn display(v: I) -> Result<String, ScanError> {
    let cents = |x: R, upper: bool| -> Result<String, ScanError> {
        let scaled = x.checked_mul(R::integer(100))?;
        let (n, d) = (scaled.numerator(), scaled.denominator());
        let q = n.div_euclid(d) + i128::from(upper && n.rem_euclid(d) != 0);
        Ok(format!("{}.{:02}", q / 100, q % 100))
    };
    let lo = cents(v.lo(), false)?;
    let hi = cents(v.hi(), true)?;
    Ok(if lo == hi {
        lo
    } else {
        format!("{lo} to {hi}")
    })
}

fn answer(scan: Scan, result: Reading) -> Result<String, ScanError> {
    let trace = &result.trace;
    let heat = &result.integral;
    let terminal_mw = match &trace.tail {
        Some(DscTail::FirstOrderReturnWithEndpointError {
            terminal_correction_mw,
            ..
        }) => *terminal_correction_mw,
        _ => I::point(R::ZERO),
    };
    let mut samples = Vec::with_capacity(trace.samples.len());
    for row in &trace.samples {
        samples.push(format!(
            r#"{{"time_s":"{}","temperature_K":"{}","indicated_mW":"{}","baseline_mW":"{}"}}"#,
            row.time_s,
            scan.temperature_k(row.time_s)?,
            row.indicated_mw,
            row.baseline_mw,
        ));
    }
    let inputs = format!(
        concat!(
            r#"{{"card":"GF-02a","direction":"heating","pcm_mass_fraction":"{}","matrix_mass_fraction":"{}","#,
            r#""mass_mg":"{}","area_mm2":"{}","rate_K_min":"{}","through_K":"{}","lag_s":"{}","gain":"{}"}}"#,
        ),
        scan.pcm_fraction,
        R::ONE.checked_sub(scan.pcm_fraction)?,
        scan.mass_mg,
        scan.area_mm2,
        scan.rate_k_min,
        scan.through_k,
        scan.lag_s,
        scan.gain,
    );
    let reading = format!(
        concat!(
            r#"{{"onset_10pct_K":"{}","peak_K":"{}","peak_excess_mW":"{}","#,
            r#""window_J_g_core":"{}","omitted_J_g_core":"{}","full_J_g_core":"{}","#,
            r#""latent_J_g_coupon":"{}","sensible_J_g_coupon":"{}","total_J_g_coupon":"{}","#,
            r#""latent_mJ":"{}","latent_J_m2":"{}"}}"#,
        ),
        display(result.onset_k)?,
        display(result.peak_k)?,
        display(result.peak_excess_mw)?,
        display(heat.window_j_per_g)?,
        display(heat.omitted_j_per_g)?,
        display(heat.full_j_per_g)?,
        display(result.latent_j_g)?,
        display(I::point(result.sensible_j_g))?,
        display(result.total_j_g)?,
        display(result.latent_mj)?,
        display(result.latent_j_m2)?,
    );
    let reduction = format!(
        concat!(
            r#"{{"core_mass_mg":"{}","correction_gain":"{}","window_correction_mJ":{},"terminal_correction_mW":{},"#,
            r#""trapezoid_mJ":"{}","full_indicated_mJ":{},"window_J_g_core":{},"omitted_J_g_core":{},"#,
            r#""full_J_g_core":{},"latent_J_g_coupon":{},"sensible_J_g_coupon":"{}","total_J_g_coupon":{},"#,
            r#""latent_mJ":{},"latent_J_m2":{},"onset_10pct_K":{},"peak_K":{},"peak_excess_mW":{}}}"#,
        ),
        trace.sample_mass_mg.lo(),
        trace.correction_gain.lo(),
        exact(trace.window_correction_mj),
        exact(terminal_mw),
        heat.trapezoid_mj,
        exact(heat.full_indicated_mj),
        exact(heat.window_j_per_g),
        exact(heat.omitted_j_per_g),
        exact(heat.full_j_per_g),
        exact(result.latent_j_g),
        result.sensible_j_g,
        exact(result.total_j_g),
        exact(result.latent_mj),
        exact(result.latent_j_m2),
        exact(result.onset_k),
        exact(result.peak_k),
        exact(result.peak_excess_mw),
    );
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.virtual-dsc.v1","ok":true,"model_status":"Estimated","authority":"unadmitted","#,
            r#""synthetic":true,"admitted":false,"grants":[],"inputs":{},"reading":{},"reduction":{},"samples":[{}],"#,
            r#""scope":"Synthetic melt only. One face, equilibrium, no heat loss or cooling prediction. No measured card.","#,
            r#""assumptions":["Linear melting over 299.15 to 303.15 K at 200 J/g core. Only the PCM melts.","#,
            r#""The matrix and core heat capacities are 1.5 and 2 J/(g K). Constant equilibrated sensible baseline.","#,
            r#""Endotherm positive. Known gain, ideal or first-order lag. Onset at 10% of continuous peak excess.","#,
            r#""Bounds cover sampling, rounding and the return to baseline. No material or calibration error included."]}}"#,
        ),
        inputs,
        reading,
        reduction,
        samples.join(","),
    ))
}

fn evaluate(args: &[String]) -> Result<String, ScanError> {
    if matches!(args, [flag] if flag == "--help" || flag == "-h") {
        return Ok(format!(
            concat!(
                r#"{{"schema":"fchem.virtual-dsc.help.v1","usage":{},"#,
                r#""scope":"Synthetic heating only. Start at 293.15 K. All seven values use increments of 0.001.","#,
                r#""options":["--pcm-fraction 0.001 to 1 by mass. The balance is matrix.","#,
                r#""--mass-mg 1 to 1000 for the whole coupon.","--area-mm2 1 to 1000000 for one face.","#,
                r#""--rate-k-min 2 to 10 K/min.","--through-k 303.15 to 313.15 K.","#,
                r#""--lag-s 0 to 120 seconds. A lag of zero selects the ideal instrument.","#,
                r#""--gain 0.5 to 2 multiplies indicated power. Heat is corrected for this gain."]}}"#,
            ),
            string(USAGE),
        ));
    }
    let scan = parse(args)?;
    answer(scan, scan.run()?)
}

pub fn execute(args: &[String]) -> CliOutcome {
    match evaluate(args) {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => CliOutcome {
            output: format!(
                r#"{{"schema":"fchem.refusal.v1","ok":false,"code":{},"reason":{},"next_actions":{}}}"#,
                string(error.code),
                string(&error.reason),
                strings(error.next_actions.iter().map(String::as_str)),
            ),
            exit_code: 2,
        },
    }
}

pub fn main() -> ExitCode {
    let response = match design::process_arguments() {
        Ok(args) => execute(&args),
        Err(err) => design::refused(err),
    };
    println!("{}", response.output);
    ExitCode::from(response.exit_code)
}

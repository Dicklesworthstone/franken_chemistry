//! Fixed-original-mass melting retention from one saved series (TASK-J-A-05-01).
use crate::envelope::{Outcome, Refused};
use crate::json::string;
use crate::sources::Sources;
use fchem_durability::retention::{self, GainMode, Observation, Series};
use fchem_elements::codec::document_hash;
use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::basis::pcm_budget::trace::{DscTail, HeatFlowSign};
use fchem_formulation::recipe::toml::MAX_DOCUMENT_BYTES;

pub(crate) const USAGE: &str = "fchem durability retention FILE|- [--through-k TEMPERATURE | --between-k LOW HIGH [--offset-k MIN MAX]]";

pub(crate) fn interval(v: I) -> String {
    format!(r#"{{"lo":"{}","hi":"{}"}}"#, v.lo(), v.hi())
}

pub(crate) fn sign_convention(row: &Observation) -> &'static str {
    match row.scan.trace.sign {
        HeatFlowSign::EndothermPositive => "endotherm-positive",
        HeatFlowSign::ExothermPositive => "exotherm-positive",
    }
}

pub(crate) fn gain_mode(mode: GainMode) -> &'static str {
    match mode {
        GainMode::Shared => "shared",
        GainMode::PerScan => "per_scan",
    }
}

fn observation(row: &Observation) -> Outcome {
    let scan = &row.scan;
    let trace = &scan.trace;
    let sign = sign_convention(row);
    let (method, source) = match &trace.tail {
        Some(DscTail::Bounded { source, .. }) => ("bounded", source),
        Some(
            DscTail::FirstOrderReturn { source, .. }
            | DscTail::FirstOrderReturnWithEndpointError { source, .. },
        ) => ("first-order-return", source),
        None => {
            return Err(Refused::internal(
                "a reduced melting scan has no tail support",
            ));
        }
    };
    let percent = row.retention.checked_mul(I::point(R::integer(100)))?;
    Ok(format!(
        concat!(
            r#"{{"cycle_index":{},"scan_id":{},"history":{},"remaining_mass_mg":{},"samples":{},"#,
            r#""sign_convention":"{}","gain_source":{},"correction_gain":{},"reduction_source":{},"#,
            r#""trapezoid_mJ":"{}","window_correction_mJ":{},"tail_method":"{}","tail_source":{},"#,
            r#""window_J_g_original":{},"omitted_J_g_original":{},"full_indicated_mJ":{},"#,
            r#""total_mJ":{},"J_g_original":{},"retention":{},"retention_percent":{}}}"#,
        ),
        scan.cycle_index,
        string(&scan.scan_id),
        string(&scan.history),
        scan.remaining_mass_mg
            .map_or_else(|| "null".to_owned(), interval),
        trace.samples.len(),
        sign,
        string(&scan.gain_source),
        interval(trace.correction_gain),
        string(&trace.reduction_source),
        row.heat.trapezoid_mj,
        interval(trace.window_correction_mj),
        method,
        string(source),
        interval(row.heat.window_j_per_g),
        interval(row.heat.omitted_j_per_g),
        interval(row.heat.full_indicated_mj),
        interval(row.total_mj),
        interval(row.heat.full_j_per_g),
        interval(row.retention),
        interval(percent),
    ))
}

fn ramp_json(ramp: &retention::Ramp) -> String {
    let cycles: Vec<_> = ramp
        .cycles
        .iter()
        .map(|row| {
            format!(
                concat!(
                    r#"{{"cycle_index":{},"in_window_mJ":"{}","indicated_mJ":{},"total_mJ":{},"#,
                    r#""J_g_original":{},"fraction_of_scan":{},"fraction_of_initial_full":{}}}"#,
                ),
                row.cycle_index,
                row.in_window_mj,
                interval(row.indicated_mj),
                interval(row.total_mj),
                interval(row.j_per_g_original),
                row.fraction_of_scan
                    .map_or_else(|| "null".to_owned(), interval),
                interval(row.fraction_of_initial_full),
            )
        })
        .collect();
    format!(
        concat!(
            r#""ramp":{{"through_K":"{}","elapsed_s":"{}","cycles":[{}],"#,
            r#""scope":"Cumulative signal on the programmed ramp assuming linear interpolation of excess power. "#,
            r#"Includes possible heat before the first sample. No inference of specimen temperature, "#,
            r#"phase fraction or delivered cooling."}},"#,
        ),
        ramp.through_k,
        ramp.elapsed_s,
        cycles.join(","),
    )
}

fn band_json(band: &retention::Band) -> String {
    let cycles: Vec<_> = band
        .cycles
        .iter()
        .map(|reading| {
            let row = &reading.response;
            format!(
                concat!(
                    r#"{{"cycle_index":{},"indicated_mJ":"{}","total_mJ":{},"J_g_original":{},"#,
                    r#""fraction_of_scan":{},"fraction_of_initial_full":{},"retained_in_band":{},"#,
                    r#""change_J_g_original":{}}}"#,
                ),
                row.cycle_index,
                row.in_window_mj,
                interval(row.total_mj),
                interval(row.j_per_g_original),
                row.fraction_of_scan
                    .map_or_else(|| "null".to_owned(), interval),
                interval(row.fraction_of_initial_full),
                reading
                    .retention
                    .map_or_else(|| "null".to_owned(), interval),
                interval(reading.change_j_per_g_original),
            )
        })
        .collect();
    format!(
        concat!(
            r#""band":{{"start_K":"{}","end_K":"{}","duration_s":"{}","cycles":[{}],"#,
            r#""scope":"Signal strictly within the two programmed temperatures by linear interpolation, "#,
            r#"excluding omitted tails. Retained in band divides by the same band on the initial scan. "#,
            r#"A missing ratio has a possibly zero denominator. No inference of delivered cooling or recharge."}},"#,
        ),
        band.start_k,
        band.end_k,
        band.duration_s,
        cycles.join(","),
    )
}

fn corrected_json(band: &retention::CorrectedBand) -> String {
    let cycles: Vec<_> = band.cycles.iter().map(|row| {
        format!(
            concat!(
                r#"{{"cycle_index":{},"indicated_mJ":{},"total_mJ":{},"J_g_original":{},"#,
                r#""change_J_g_original":{},"min_heat_offset_K":"{}","max_heat_offset_K":"{}","#,
                r#""min_change_offset_K":"{}","max_change_offset_K":"{}"}}"#,
            ),
            row.cycle_index,
            interval(row.indicated_mj),
            interval(row.total_mj),
            interval(row.j_per_g_original),
            interval(row.change_j_per_g_original),
            row.min_heat_offset_k,
            row.max_heat_offset_k,
            row.min_change_offset_k,
            row.max_change_offset_k,
        )
    }).collect();
    format!(
        concat!(
            r#""corrected_band":{{"start_K":"{}","end_K":"{}","offset_K":{},"duration_s":"{}","cycles":[{}],"#,
            r#""scope":"Corrected K equals programmed K plus one additive offset for both edges and all scans. "#,
            r#"Linear interpolation within the recorded window. Heat excludes omitted tails. "#,
            r#"The offset for one extreme need not give another. No contact heat or phase identity inferred."}},"#,
        ),
        band.start_k,
        band.end_k,
        interval(band.offset_k),
        band.duration_s,
        cycles.join(","),
    )
}

fn report(series: &Series, text: &str, partial: &str) -> Outcome {
    let p = &series.program;
    let gain = gain_mode(p.gain_mode);
    let readings: Result<Vec<String>, _> = series.observations.iter().map(observation).collect();
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.pcm-retention.v1","property":"pcm_latent_retention","origin":{},"#,
            r#""specimen":{},"sample":"whole-composite","capsule_state":{},"cycle_kind":{},"cycle_descriptor":{},"#,
            r#""mass_basis":"original","original_mass_mg":{},"mass_source":{},"baseline_method":{},"#,
            r#""window_K":{},"scan_rate_K_min":"{}","gain_mode":"{}","cycles":[{}],"#,
            r#"{}"input_blake3":"b3:{}","source_documents_verified":false,"admitted":false,"grants":[],"#,
            r#""product_verdict":"Indeterminate","scope":"One coupon under the declared program. "#,
            r#"No product threshold is set. A change in melting heat alone cannot identify leakage or service life."}}"#,
        ),
        string(&p.origin),
        string(&p.specimen),
        string(&p.capsule_state),
        string(&p.cycle_kind),
        string(&p.cycle_descriptor),
        interval(p.original_mass_mg),
        string(&p.mass_source),
        string(&p.baseline_method),
        interval(p.window_k),
        p.scan_rate_k_min,
        gain,
        readings?.join(","),
        partial,
        document_hash(text.as_bytes()).to_hex(),
    ))
}

pub(crate) fn read<'a>(file: &str, sources: &'a Sources) -> Result<&'a str, Refused> {
    let text = sources.text(file).map_err(|e| {
        Refused::usage(
            format!("cannot read {file}: {e}"),
            "Check the path and UTF-8 encoding.",
        )
    })?;
    if text.len() > MAX_DOCUMENT_BYTES {
        return Err(Refused::resource(
            "FCHEM-WK-BUDGET",
            format!("{file} exceeds {MAX_DOCUMENT_BYTES} bytes"),
            "Supply one coupon and up to 64 scans within 256 KiB.",
        ));
    }
    Ok(text)
}

pub(crate) fn problem(file: &str, e: fchem_rung_meso::dsc::ScanError) -> Refused {
    let reason = format!("{file}: {}", e.reason);
    let fix = e.next_actions.join(" ");
    if e.code == "FCHEM-IO-SCHEMA-INVALID" {
        Refused::usage(reason, fix)
    } else {
        Refused::typed(e.code, reason, fix)
    }
}

enum Readout {
    Full,
    Through(R),
    Between(R, R),
    Corrected(R, R, I),
}

fn endpoint(value: &str) -> Result<R, Refused> {
    value.parse::<R>().map_err(|e| {
        Refused::usage(
            format!("invalid --between-k endpoint {value:?}: {}", e.reason),
            "Supply two increasing programmed temperatures in K as integers, decimals or ratios.",
        )
    })
}

fn offsets(a: &str, b: &str) -> Result<I, Refused> {
    let offset = |word: &str| {
        word.parse::<R>().map_err(|e| {
        Refused::usage(
            format!("invalid --offset-k value {word:?}: {}", e.reason),
            "Supply the lower and upper additive thermometer corrections in K as signed numbers.",
        )
    })
    };
    I::new(offset(a)?, offset(b)?).map_err(|_| {
        Refused::usage(
            "the minimum --offset-k correction exceeds its maximum",
            "Give the smaller correction first. Repeat a value for one known correction.",
        )
    })
}

fn arguments(args: &[String]) -> Result<(&str, Readout), Refused> {
    if let Some(flag) = args.iter().find(|word| {
        word.starts_with("--")
            && !matches!(word.as_str(), "--through-k" | "--between-k" | "--offset-k")
    }) {
        return Err(Refused::usage(
            format!("unknown argument {flag}"),
            format!("Usage: {USAGE}"),
        ));
    }
    let (file, readout) = match args {
        [file] if !file.starts_with("--") => (file, Readout::Full),
        [file, flag, value] if !file.starts_with("--") && flag == "--through-k" => {
            let parsed = value.parse::<R>().map_err(|e| Refused::usage(
                format!("invalid --through-k: {}", e.reason),
                "Supply one finite programmed temperature in K as an integer, decimal or ratio.",
            ))?;
            (file, Readout::Through(parsed))
        }
        [file, flag, low, high] if !file.starts_with("--") && flag == "--between-k" => {
            (file, Readout::Between(endpoint(low)?, endpoint(high)?))
        }
        [file, flag, low, high, correction, a, b]
            if !file.starts_with("--") && flag == "--between-k" && correction == "--offset-k" =>
        {
            (
                file,
                Readout::Corrected(endpoint(low)?, endpoint(high)?, offsets(a, b)?),
            )
        }
        _ if args.iter().any(|arg| arg == "--offset-k") => {
            return Err(Refused::usage(
                "--offset-k takes two signed corrections after --between-k LOW HIGH",
                format!("Usage: {USAGE}"),
            ));
        }
        _ => {
            return Err(Refused::usage(
                "expected one cycling record and at most one of --through-k or --between-k",
                format!("Usage: {USAGE}"),
            ));
        }
    };
    Ok((file, readout))
}

pub(crate) fn takes_input(args: &[String]) -> bool {
    arguments(args).is_ok()
}

pub(crate) fn run(args: &[String], sources: &Sources) -> Outcome {
    let (file, readout) = arguments(args)?;
    let text = read(file, sources)?;
    let (series, partial) = match readout {
        Readout::Full => retention::analyze(text).map(|series| (series, String::new())),
        Readout::Through(k) => {
            retention::analyze_through(text, k).map(|(series, ramp)| (series, ramp_json(&ramp)))
        }
        Readout::Between(low, high) => retention::analyze_between(text, low, high)
            .map(|(series, band)| (series, band_json(&band))),
        Readout::Corrected(low, high, offset) => {
            retention::analyze_corrected(text, low, high, offset)
                .map(|(series, band)| (series, corrected_json(&band)))
        }
    }
    .map_err(|e| problem(file, e))?;
    report(&series, text, &partial)
}

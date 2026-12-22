//! Bounded PROT-TACK-01 withdrawal document format shared by both commands.
use fchem_durability::{
    MAX_TACK_SAMPLES, ProbeTackMethod, ProbeTackTrace, Rational, Refusal, RefusalCode, Result,
    TackCalibration, TackTraceOrigin, WithdrawalSample,
};
use fchem_elements::RationalInterval;
use std::collections::BTreeMap;

pub(super) fn invalid(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::ExtractUndefined,
        reason,
        "Use the documented probe_tack key=value format and sample=separation_m,force_n rows.",
    )
}

fn take<'a>(fields: &mut BTreeMap<&str, &'a str>, name: &str) -> Result<&'a str> {
    fields.remove(name).ok_or_else(|| {
        Refusal::new(
            RefusalCode::MissingAxis,
            format!("missing {name}"),
            format!("Supply the required {name} field."),
        )
    })
}

fn number(value: &str, field: &str) -> Result<Rational> {
    value.parse().map_err(|error: Refusal| {
        if error.code == RefusalCode::Overflow {
            error
        } else {
            invalid(format!(
                "{field} requires a finite decimal, integer or fraction"
            ))
        }
    })
}

fn interval(value: &str, field: &str) -> Result<RationalInterval> {
    let (lo, hi) = value
        .split_once(',')
        .ok_or_else(|| invalid(format!("{field} needs low,high bounds")))?;
    let (lo, hi) = (number(lo.trim(), field)?, number(hi.trim(), field)?);
    if lo > hi {
        return Err(invalid(format!("{field} bounds are reversed")));
    }
    RationalInterval::new(lo, hi)
}

pub(super) struct AcquisitionLocation {
    pub(super) probe_site: String,
    pub(super) exposure_protocol: String,
}

pub(super) fn parse(
    document: &str,
) -> Result<(
    ProbeTackTrace,
    Option<TackCalibration>,
    Option<AcquisitionLocation>,
)> {
    let mut fields = BTreeMap::new();
    let mut samples = Vec::new();
    for (index, line) in document.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, value) = line
            .split_once('=')
            .ok_or_else(|| invalid(format!("expected key=value at line {}", index + 1)))?;
        let (name, value) = (name.trim(), value.trim());
        if name == "sample" {
            if samples.len() == MAX_TACK_SAMPLES {
                return Err(invalid("too many withdrawal samples"));
            }
            let (x, y) = value
                .split_once(',')
                .ok_or_else(|| invalid("sample needs two columns"))?;
            samples.push(WithdrawalSample {
                separation_m: number(x.trim(), "separation_m")?,
                tensile_force_n: number(y.trim(), "tensile_force_n")?,
            });
        } else if fields.insert(name, value).is_some() {
            return Err(invalid(format!("duplicate field {name}")));
        }
    }
    let origin = match take(&mut fields, "origin")? {
        "declared-measurement" => TackTraceOrigin::DeclaredMeasurement,
        "synthetic-control" => TackTraceOrigin::SyntheticControl,
        _ => {
            return Err(invalid(
                "origin must be declared-measurement or synthetic-control",
            ));
        }
    };
    let method = ProbeTackMethod {
        probe_material: take(&mut fields, "probe_material")?.into(),
        probe_geometry: take(&mut fields, "probe_geometry")?.into(),
        probe_surface_finish: take(&mut fields, "probe_surface_finish")?.into(),
        contact_time_s: number(take(&mut fields, "contact_time_s")?, "contact_time_s")?,
        contact_pressure_pa: number(
            take(&mut fields, "contact_pressure_pa")?,
            "contact_pressure_pa",
        )?,
        debond_rate_m_s: number(take(&mut fields, "debond_rate_m_s")?, "debond_rate_m_s")?,
        temperature_k: number(take(&mut fields, "temperature_k")?, "temperature_k")?,
        relative_humidity: number(take(&mut fields, "relative_humidity")?, "relative_humidity")?,
        film_thickness_m: number(take(&mut fields, "film_thickness_m")?, "film_thickness_m")?,
        substrate: take(&mut fields, "substrate")?.into(),
        contamination: take(&mut fields, "contamination")?.into(),
    };
    let trace = ProbeTackTrace {
        method,
        origin,
        specimen: take(&mut fields, "specimen")?.into(),
        checkpoint: take(&mut fields, "checkpoint")?.into(),
        trace_source: take(&mut fields, "trace_source")?.into(),
        baseline_source: take(&mut fields, "baseline_source")?.into(),
        original_area_m2: number(take(&mut fields, "original_area_m2")?, "original_area_m2")?,
        area_source: take(&mut fields, "area_source")?.into(),
        failure_mode: take(&mut fields, "failure_mode")?.into(),
        residue: take(&mut fields, "residue")?.into(),
        samples,
    };
    let calibration = if let Some(source) = fields.remove("calibration_source") {
        Some(TackCalibration {
            source: source.into(),
            baseline_offset_n: interval(
                take(&mut fields, "baseline_offset_n")?,
                "baseline_offset_n",
            )?,
            force_gain: interval(take(&mut fields, "force_gain")?, "force_gain")?,
            separation_gain: interval(take(&mut fields, "separation_gain")?, "separation_gain")?,
            original_area_m2: interval(take(&mut fields, "area_support_m2")?, "area_support_m2")?,
        })
    } else {
        None
    };
    let location = match (
        fields.remove("probe_site"),
        fields.remove("exposure_protocol"),
    ) {
        (None, None) => None,
        (Some(site), Some(protocol))
            if [site, protocol].iter().all(|v| {
                !v.trim().is_empty() && v.len() <= 1024 && !v.chars().any(char::is_control)
            }) =>
        {
            Some(AcquisitionLocation {
                probe_site: site.into(),
                exposure_protocol: protocol.into(),
            })
        }
        _ => {
            return Err(invalid(
                "probe_site and exposure_protocol must be supplied together as nonblank acquisition labels",
            ));
        }
    };
    if let Some(name) = fields.keys().next() {
        return Err(invalid(format!("unknown field {name}")));
    }
    Ok((trace, calibration, location))
}

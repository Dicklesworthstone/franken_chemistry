//! The two document formats of PROT-TACK-01, read from text that the caller already holds.
//!
//! [`Withdrawal`] is one force trace with its method, area and calibration. [`panel`] links such traces to a complete
//! schedule of visits. Nothing here opens a file, and nothing fills in what a document leaves out.

pub mod panel;

use std::collections::BTreeMap;

use crate::{
    MAX_TACK_SAMPLES, ProbeTackMethod, ProbeTackTrace, Rational, Refusal, RefusalCode, Result,
    TackCalibration, TackTraceOrigin, WithdrawalSample,
};
use fchem_elements::RationalInterval;

/// The most bytes in one document.
pub const MAX_DOCUMENT_BYTES: usize = 1024 * 1024;

pub(crate) fn invalid(reason: impl Into<String>) -> Refusal {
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

/// A decimal, an integer or a fraction. Machines also write decimals with a power of ten, such as `1.25E-03`.
fn exact(value: &str) -> Result<Rational> {
    let split = value.split_once(['e', 'E']);
    let Some((digits, Ok(power @ -30..=30))) = split.map(|(d, p)| (d, p.parse::<i32>())) else {
        return value.parse();
    };
    if digits.contains('/') {
        return value.parse();
    }
    let mut scale = Rational::ONE;
    for _ in 0..power.unsigned_abs() {
        scale = scale.checked_mul(Rational::integer(10))?;
    }
    let digits: Rational = digits.parse()?;
    if power < 0 {
        digits.checked_div(scale)
    } else {
        digits.checked_mul(scale)
    }
}

fn number(value: &str, field: &str) -> Result<Rational> {
    exact(value).map_err(|error: Refusal| {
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

/// Where and under what exposure the trace was taken, as the acquisition itself recorded it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcquisitionLocation {
    pub probe_site: String,
    pub exposure_protocol: String,
}

/// One document of a single pull-off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Withdrawal {
    pub trace: ProbeTackTrace,
    /// The five calibration rows. All of them or none.
    pub calibration: Option<TackCalibration>,
    /// `probe_site` and `exposure_protocol`. Both or neither.
    pub location: Option<AcquisitionLocation>,
}

impl Withdrawal {
    /// Read `key=value` and `sample=separation_m,tensile_force_n` lines. A repeated, unknown or missing field is refused.
    pub fn parse(document: &str) -> Result<Self> {
        if document.len() > MAX_DOCUMENT_BYTES {
            return Err(invalid("trace document exceeds 1 MiB"));
        }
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
                // A trace can be restricted, so a refusal names the line and never quotes it.
                let at_line = |mut refusal: Refusal| {
                    refusal.reason = format!("line {}: {}", index + 1, refusal.reason);
                    refusal
                };
                if samples.len() == MAX_TACK_SAMPLES {
                    return Err(invalid("too many withdrawal samples"));
                }
                let (x, y) = value
                    .split_once(',')
                    .ok_or_else(|| at_line(invalid("sample needs two columns")))?;
                samples.push(WithdrawalSample {
                    separation_m: number(x.trim(), "separation_m").map_err(at_line)?,
                    tensile_force_n: number(y.trim(), "tensile_force_n").map_err(at_line)?,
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
            relative_humidity: number(
                take(&mut fields, "relative_humidity")?,
                "relative_humidity",
            )?,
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
                separation_gain: interval(
                    take(&mut fields, "separation_gain")?,
                    "separation_gain",
                )?,
                original_area_m2: interval(
                    take(&mut fields, "area_support_m2")?,
                    "area_support_m2",
                )?,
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
        Ok(Self {
            trace,
            calibration,
            location,
        })
    }
}

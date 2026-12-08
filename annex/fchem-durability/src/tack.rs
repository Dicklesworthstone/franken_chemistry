//! Sampled PROT-TACK-01 withdrawal endpoints (§8.3, §23.4, §39).
//! Values describe an authored trace under piecewise-linear interpolation.
//! Neither a measurement-event registration nor an acceptance decision is made here.

use crate::{Rational, Refusal, RefusalCode, Result};

pub const MAX_TACK_SAMPLES: usize = 16_384;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TackTraceOrigin {
    /// The caller identifies the source as a physical measurement.
    DeclaredMeasurement,
    /// A synthetic trace with known answers for the reduction.
    SyntheticControl,
}

/// Method axes of one withdrawal. All quantities use the units in their names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeTackMethod {
    pub probe_material: String,
    /// Includes shape and dimensions, e.g. "flat punch, 10 mm diameter".
    pub probe_geometry: String,
    pub probe_surface_finish: String,
    pub contact_time_s: Rational,
    pub contact_pressure_pa: Rational,
    pub debond_rate_m_s: Rational,
    pub temperature_k: Rational,
    /// Fraction from zero to one, inclusive.
    pub relative_humidity: Rational,
    pub film_thickness_m: Rational,
    pub substrate: String,
    pub contamination: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WithdrawalSample {
    pub separation_m: Rational,
    /// Baseline-corrected. Positive means tension, negative means compression.
    pub tensile_force_n: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeTackTrace {
    pub method: ProbeTackMethod,
    pub origin: TackTraceOrigin,
    pub specimen: String,
    pub checkpoint: String,
    pub trace_source: String,
    pub baseline_source: String,
    /// Original contact area, not the evolving load-bearing area.
    pub original_area_m2: Rational,
    pub area_source: String,
    pub failure_mode: String,
    pub residue: String,
    pub samples: Vec<WithdrawalSample>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TackReduction<'a> {
    pub trace: &'a ProbeTackTrace,
    /// Maximum sampled tensile force divided by original area.
    pub max_stress_pa: Rational,
    /// Integral of positive tensile force over withdrawal, per original area.
    pub work_j_m2: Rational,
}

fn undefined(reason: &str) -> Refusal {
    Refusal::new(
        RefusalCode::ExtractUndefined,
        reason,
        "Supply a complete baseline-corrected withdrawal, increasing separation in m, tension positive in N, and a sourced positive original contact area in m².",
    )
}

fn missing(axis: &str) -> Refusal {
    Refusal::new(
        RefusalCode::MissingAxis,
        format!("missing or invalid probe-tack field: {axis}"),
        "Supply the PROT-TACK-01 method axes and the specimen, checkpoint, baseline, area and trace sources; record unknown failure mode or residue explicitly.",
    )
}

impl ProbeTackTrace {
    /// Reduce the tensile part of the complete debond segment. Starts and ends
    /// at or below the declared zero-force baseline. A segment crossing zero
    /// contributes only its tensile triangle under linear interpolation.
    pub fn reduce(&self) -> Result<TackReduction<'_>> {
        let method = &self.method;
        for (axis, value) in [
            ("probe_material", &method.probe_material),
            ("probe_geometry", &method.probe_geometry),
            ("probe_surface_finish", &method.probe_surface_finish),
            ("substrate", &method.substrate),
            ("contamination", &method.contamination),
            ("specimen", &self.specimen),
            ("checkpoint", &self.checkpoint),
            ("trace_source", &self.trace_source),
            ("baseline_source", &self.baseline_source),
            ("area_source", &self.area_source),
            ("failure_mode", &self.failure_mode),
            ("residue", &self.residue),
        ] {
            if value.trim().is_empty() || value.len() > 1024 || value.chars().any(char::is_control) {
                return Err(missing(axis));
            }
        }
        for (axis, value) in [
            ("debond_rate_m_s", method.debond_rate_m_s),
            ("temperature_k", method.temperature_k),
            ("film_thickness_m", method.film_thickness_m),
        ] {
            if value <= Rational::ZERO {
                return Err(missing(axis));
            }
        }
        if method.contact_pressure_pa.is_negative() || method.contact_time_s.is_negative() {
            return Err(missing("contact pressure or dwell time"));
        }
        if !(Rational::ZERO..=Rational::ONE).contains(&method.relative_humidity) {
            return Err(missing("relative_humidity"));
        }
        if self.original_area_m2 <= Rational::ZERO {
            return Err(undefined("original contact area must be strictly positive"));
        }
        if !(2..=MAX_TACK_SAMPLES).contains(&self.samples.len()) {
            return Err(undefined("withdrawal requires between 2 and 16384 samples"));
        }
        if self.samples[0].tensile_force_n > Rational::ZERO
            || self.samples[self.samples.len() - 1].tensile_force_n > Rational::ZERO
        {
            return Err(undefined("withdrawal omits a tensile onset or return to baseline"));
        }
        let mut peak = Rational::ZERO;
        let mut work = Rational::ZERO;
        for pair in self.samples.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if b.separation_m <= a.separation_m {
                return Err(undefined("withdrawal separation must increase strictly"));
            }
            let high = a.tensile_force_n.max(b.tensile_force_n);
            if high <= Rational::ZERO {
                continue;
            }
            peak = peak.max(high);
            let low = a.tensile_force_n.min(b.tensile_force_n);
            let width = b.separation_m.checked_sub(a.separation_m)?;
            let (tensile_width, force_sum) = if low.is_negative() {
                let fraction = high.checked_div(high.checked_sub(low)?)?;
                (width.checked_mul(fraction)?, high)
            } else {
                (width, high.checked_add(low)?)
            };
            work = work.checked_add(
                force_sum.checked_div(Rational::integer(2))?.checked_mul(tensile_width)?,
            )?;
        }
        Ok(TackReduction {
            trace: self,
            max_stress_pa: peak.checked_div(self.original_area_m2)?,
            work_j_m2: work.checked_div(self.original_area_m2)?,
        })
    }
}

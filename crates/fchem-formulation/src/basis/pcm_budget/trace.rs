//! Finite-window reduction of a single core DSC branch (plan §48.6, CG3-10).
//! The sign-corrected excess power is interpolated linearly in time. A supplied
//! signed area correction covers sampling, noise and baseline residuals on that
//! window. The two sides outside the window require separate support.

use super::DscBranch;
use crate::units::{label, positive_bounds};
use crate::{FormulationCode, FormulationRefusal, FormulationResult, Rational, RationalInterval};

pub const MAX_DSC_SAMPLES: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeatFlowSign {
    EndothermPositive,
    ExothermPositive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DscSample {
    pub time_s: Rational,
    pub indicated_mw: Rational,
    pub baseline_mw: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DscTail {
    /// Bounds on all omitted branch-oriented indicated heat before and after the window.
    Bounded { indicated_mj: RationalInterval, source: String },
    /// The instrument was equilibrated before this isolated event, the event input
    /// has ended at the last reading and the remaining indicated excess decays
    /// exponentially to the declared baseline with this time constant.
    FirstOrderReturn { tau_s: RationalInterval, source: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreDscTrace {
    pub sign: HeatFlowSign,
    pub samples: Vec<DscSample>,
    pub sample_mass_mg: RationalInterval,
    /// True mW per indicated excess mW, shared over the complete acquisition.
    pub correction_gain: RationalInterval,
    /// Signed true-minus-interpolated window area, in branch-oriented indicated mJ.
    pub window_correction_mj: RationalInterval,
    /// Record supporting sample mass, instrument calibration, baseline and window correction.
    pub reduction_source: String,
    pub tail: Option<DscTail>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DscIntegral {
    pub trapezoid_mj: Rational,
    pub window_j_per_g: RationalInterval,
    pub omitted_j_per_g: RationalInterval,
    /// Full area before the common power correction and mass normalization.
    pub full_indicated_mj: RationalInterval,
    pub full_j_per_g: RationalInterval,
}

fn invalid(reason: &str, action: &str) -> FormulationRefusal {
    FormulationRefusal::new(FormulationCode::CompositionEnclosure, reason, action)
}

impl CoreDscTrace {
    fn power(&self, sample: &DscSample, branch: DscBranch) -> FormulationResult<Rational> {
        let increasing = matches!((branch, self.sign),
            (DscBranch::Melting, HeatFlowSign::EndothermPositive) |
            (DscBranch::Crystallization, HeatFlowSign::ExothermPositive));
        Ok(if increasing {
            sample.indicated_mw.checked_sub(sample.baseline_mw)?
        } else {
            sample.baseline_mw.checked_sub(sample.indicated_mw)?
        })
    }

    /// Corrected full-transition magnitude, conditional on the declared branch,
    /// time interpolation, gain, sample mass, and omitted heat. Opposite-signed
    /// excursions within the trace are retained in the integral.
    pub fn integrate(&self, branch: DscBranch) -> FormulationResult<DscIntegral> {
        if !(2..=MAX_DSC_SAMPLES).contains(&self.samples.len()) {
            return Err(invalid("DSC requires 2..=4096 time-ordered observations",
                "Supply a bounded series covering the same branch of the identified scan."));
        }
        label(&self.reduction_source, "DSC reduction and calibration source")?;
        positive_bounds(self.sample_mass_mg, "DSC core sample mass (mg)")?;
        positive_bounds(self.correction_gain, "DSC power correction gain")?;
        let mut area = Rational::ZERO;
        for pair in self.samples.windows(2) {
            let dt = pair[1].time_s.checked_sub(pair[0].time_s)?;
            if dt <= Rational::ZERO {
                return Err(invalid("DSC times do not strictly increase",
                    "Preserve acquisition order with distinct sample times in seconds."));
            }
            let sum = self.power(&pair[0], branch)?.checked_add(self.power(&pair[1], branch)?)?;
            area = area.checked_add(sum.checked_div(Rational::integer(2))?.checked_mul(dt)?)?;
        }
        let window = RationalInterval::point(area).checked_add(self.window_correction_mj)?;
        let tail = match self.tail.as_ref() {
            None => return Err(FormulationRefusal::new(FormulationCode::DscTailUnbounded,
                "the DSC window has no bound for omitted heat",
                "Bound both omitted tails on the same branch, or supply a supported first-order return to baseline.")),
            Some(DscTail::Bounded { indicated_mj, source }) => {
                label(source, "DSC omitted heat source")?;
                if indicated_mj.lo() < Rational::ZERO {
                    return Err(invalid("the omitted branch magnitude can be negative",
                        "State a nonnegative bound for the isolated transition outside both ends."));
                }
                *indicated_mj
            }
            Some(DscTail::FirstOrderReturn { tau_s, source }) => {
                label(source, "DSC first-order response and event-support source")?;
                positive_bounds(*tau_s, "DSC response time constant (s)")?;
                let first = self.power(&self.samples[0], branch)?;
                let last = self.power(&self.samples[self.samples.len() - 1], branch)?;
                if first != Rational::ZERO || last < Rational::ZERO {
                    return Err(invalid("DSC trace is incompatible with the declared isolated first-order return",
                        "Start at the equilibrated baseline and finish with a nonnegative isolated branch residual, or use independently bounded tails."));
                }
                RationalInterval::point(last).checked_mul(*tau_s)?
            }
        };
        // mW·s / mg = mJ / mg = J/g. Sum first to retain one shared
        // calibration and sample mass, even for an uncertain signed window.
        let multiplier = self.correction_gain.checked_div(self.sample_mass_mg)?;
        let full_indicated_mj = window.checked_add(tail)?;
        let total = full_indicated_mj.checked_mul(multiplier)?;
        if total.lo() < Rational::ZERO {
            return Err(invalid("the full branch heat can be negative",
                "Review the instrument sign convention, baseline, integration window and tail support."));
        }
        Ok(DscIntegral {
            trapezoid_mj: area,
            window_j_per_g: window.checked_mul(multiplier)?,
            omitted_j_per_g: tail.checked_mul(multiplier)?,
            full_indicated_mj,
            full_j_per_g: total,
        })
    }
}

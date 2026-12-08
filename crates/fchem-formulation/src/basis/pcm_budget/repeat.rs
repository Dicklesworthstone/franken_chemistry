//! Paired melting scans following a declared rest, on one unchanged core sample.
//! The ratio describes the measured sequence under the stated transfer assumptions.

use super::{CoreDscCard, DscBranch};
use crate::units::label;
use crate::{FormulationCode, FormulationRefusal, FormulationResult, Rational, RationalInterval};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestProtocol {
    pub duration_s: Rational,
    pub temperature_k: RationalInterval,
    /// Supports the same unchanged aliquot, pan, instrument gain and sample weighing.
    pub matching_source: String,
    /// Supports full initial crystallization, complete first melt, and the
    /// specified rest trajectory before the repeat heating scan.
    pub conditioning_source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairedMeltRecovery {
    pub reference_indicated_mj: RationalInterval,
    pub repeat_indicated_mj: RationalInterval,
    /// Enclosure on the dimensionless repeat/reference integrated melting heat.
    /// No physical cap is imposed on discordant data.
    pub ratio: RationalInterval,
}

fn refused(reason: &str, repair: &str) -> FormulationRefusal {
    FormulationRefusal::new(FormulationCode::CompositionEnclosure, reason, repair)
}

pub fn paired_melt_recovery(reference: &CoreDscCard, repeat: &CoreDscCard, rest: &RestProtocol)
    -> FormulationResult<PairedMeltRecovery>
{
    label(&rest.matching_source, "paired core specimen and calibration source")?;
    label(&rest.conditioning_source, "reference and rest conditioning source")?;
    if rest.duration_s <= Rational::ZERO || rest.temperature_k.lo() <= Rational::ZERO {
        return Err(refused("rest duration and absolute temperature must be positive",
            "Provide the rest duration in seconds and the actual specimen temperature support in kelvin."));
    }
    if reference.core().id() != repeat.core().id()
        || reference.scan().branch != DscBranch::Melting || repeat.scan().branch != DscBranch::Melting
        || reference.scan().scan_rate_k_per_min != repeat.scan().scan_rate_k_per_min
        || reference.scan().cycle_index >= repeat.scan().cycle_index
    {
        return Err(refused("the paired melting scans differ in core or rate, or are out of sequence",
            "Use the same identified core on two ascending cycle indices with matched heating rates."));
    }
    let (Some((first, a)), Some((second, b))) = (reference.extraction(), repeat.extraction()) else {
        return Err(refused("shared-calibration recovery requires both original DSC acquisitions",
            "Supply time, baseline, calibration and bounded omitted heat for both melting scans."));
    };
    if first.sample_mass_mg != second.sample_mass_mg || first.correction_gain != second.correction_gain {
        return Err(refused("the paired acquisitions do not share the same mass and power gain supports",
            "Identify one unchanged specimen weighing and one correction gain valid for both acquisitions."));
    }
    if a.full_indicated_mj.lo() <= Rational::ZERO {
        return Err(refused("the reference full melting heat can be zero",
            "Supply a reference transition whose lower bound is positive after baseline and tail accounting."));
    }
    Ok(PairedMeltRecovery {
        reference_indicated_mj: a.full_indicated_mj,
        repeat_indicated_mj: b.full_indicated_mj,
        ratio: b.full_indicated_mj.checked_div(a.full_indicated_mj)?,
    })
}

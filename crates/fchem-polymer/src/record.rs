//! MWD input records (plan §13 table, §13.4; BD-038.02): an artefact as an importer reads it, every field optional,
//! turned into a validated [`Mwd`] or refused `FCHEM-IO-MWD-INVALID`.
//!
//! A record whose only distribution content is moments (Mn, Mw or Đ with neither a trace nor a named family) is
//! refused as "MWD from moments only" (§13 table; INV-ID-91): no family is chosen for it. The §29.6 catalogue names
//! no separate code for that case; the IO row's invalid-MWD code is used [U].

use crate::mwd::{
    CalibrationBasis, Dispersity, GpcTrace, MolarMass, Moments, Mwd, MwdBasis, MwdForm,
    ParametricFamily,
};
use crate::refusal::Refusal;
use fchem_elements::Rational;

/// An MWD artefact as read, before validation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MwdRecord {
    pub basis: Option<MwdBasis>,
    pub family: Option<ParametricFamily>,
    pub mn: Option<MolarMass>,
    pub mw: Option<MolarMass>,
    pub dispersity: Option<Dispersity>,
    /// `(molar mass g/mol, amount)` slices of a GPC trace.
    pub trace: Option<Vec<(Rational, Rational)>>,
    pub calibration: Option<CalibrationBasis>,
}

impl MwdRecord {
    /// Validate the record into an [`Mwd`] (CG0-12), or refuse `FCHEM-IO-MWD-INVALID`.
    pub fn into_mwd(self) -> Result<Mwd, Refusal> {
        let Some(basis) = self.basis else {
            return Err(Refusal::mwd(
                "the MWD record states no basis (missing basis)",
                "State whether the distribution is on a number or a weight basis, as the artefact does.",
            ));
        };
        let has_moments = self.mn.is_some() || self.mw.is_some() || self.dispersity.is_some();
        match (self.trace, self.family) {
            (Some(_), Some(family)) => Err(Refusal::mwd(
                format!(
                    "the record holds both a GPC trace and the parametric family {}; one artefact has one form",
                    family.name()
                ),
                "Keep the trace as the artefact; a family fitted to it is a separate, named assumption.",
            )),
            (Some(points), None) => {
                let Some(calibration) = self.calibration else {
                    return Err(Refusal::mwd(
                        "the GPC trace states no calibration basis (missing basis)",
                        "State the calibration standard, universal-calibration parameters or absolute detector.",
                    ));
                };
                let mwd = Mwd::new(
                    basis,
                    MwdForm::Tabulated {
                        trace: GpcTrace::new(points)?,
                        calibration,
                    },
                )?;
                check_stated(&mwd, self.mn, self.mw, self.dispersity)?;
                Ok(mwd)
            }
            (None, Some(family)) => {
                let moments = match (self.mn, self.mw, self.dispersity) {
                    (Some(mn), Some(mw), None) => Moments::MnMw { mn, mw },
                    (Some(mn), None, Some(dispersity)) => Moments::MnDispersity { mn, dispersity },
                    _ => {
                        return Err(Refusal::mwd(
                            format!(
                                "the {} form needs Mn and exactly one of Mw or Đ",
                                family.name()
                            ),
                            "State Mn with Mw, or Mn with Đ, as the artefact gives them.",
                        ));
                    }
                };
                Mwd::new(basis, MwdForm::Parametric { family, moments })
            }
            (None, None) if has_moments => Err(Refusal::mwd(
                "MWD from moments only: the record states moments but no distribution (INV-ID-91)",
                "Supply the GPC trace with its calibration basis, or the parametric family the artefact names; a \
                 distribution is never chosen to fit moments.",
            )),
            (None, None) => Err(Refusal::mwd(
                "the record holds no MWD artefact",
                "Supply the GPC trace or the named parametric form with its moments.",
            )),
        }
    }
}

/// Moments stated next to a trace must enclose the trace's exact moments (and Đ must satisfy Đ ≥ 1).
fn check_stated(
    mwd: &Mwd,
    mn: Option<MolarMass>,
    mw: Option<MolarMass>,
    dispersity: Option<Dispersity>,
) -> Result<(), Refusal> {
    for (name, stated, computed) in [("Mn", mn, mwd.mn()), ("Mw", mw, mwd.mw())] {
        if let Some(stated) = stated {
            let enclosure = stated.enclosure();
            if !enclosure.contains(computed.lo()) {
                return Err(Refusal::mwd(
                    format!(
                        "stated {name} {} does not enclose the trace's {name} {} g/mol",
                        stated.value(),
                        computed.lo()
                    ),
                    "Reconcile the stated moment with the trace (calibration or integration limits differ).",
                ));
            }
        }
    }
    if let Some(stated) = dispersity {
        let enclosure = stated.value().enclosure();
        if enclosure.hi() < Rational::ONE {
            return Err(Refusal::mwd(
                format!(
                    "stated dispersity {} is below 1 (Đ < 1, PD-21)",
                    stated.value()
                ),
                "Re-read Mn, Mw and Đ from the artefact: Mw ≥ Mn ≥ 10 g/mol and Đ = Mw/Mn ≥ 1 hold for every distribution.",
            ));
        }
        let computed = mwd.dispersity().lo();
        if !enclosure.contains(computed) {
            return Err(Refusal::mwd(
                format!(
                    "stated Đ {} does not enclose the trace's Đ {}",
                    stated.value(),
                    computed
                ),
                "Reconcile the stated dispersity with the trace (calibration or integration limits differ).",
            ));
        }
    }
    Ok(())
}

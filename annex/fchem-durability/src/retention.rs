//! Full melting heat after a declared cycling program on **one composite coupon** (§36.3).
//!
//! All scans use the original net composite mass. This is an extraction from supplied traces,
//! without a model of leakage, recharge, phase identity, instrument drift or service lifetime.

mod input;
mod offset;
mod ramp;

pub use offset::{CorrectedBand, CorrectedCycle, analyze_corrected};
pub use ramp::{Band, BandCycle, Ramp, RampCycle, analyze_between, analyze_through};

use std::collections::BTreeSet;

use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::DscBranch;
use fchem_formulation::basis::pcm_budget::trace::{CoreDscTrace, DscIntegral};
use fchem_rung_meso::dsc::ScanError;

type Result<T> = std::result::Result<T, ScanError>;

fn refuse(code: &'static str, reason: impl Into<String>, action: &str) -> ScanError {
    ScanError {
        code,
        reason: reason.into(),
        next_actions: vec![action.to_owned()],
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GainMode {
    /// One common unknown multiplicative correction for all of the acquisitions.
    Shared,
    /// No constraint on the corrections across scans, even for identical stated ranges.
    PerScan,
}

#[derive(Debug)]
pub struct Program {
    pub origin: String,
    pub specimen: String,
    pub capsule_state: String,
    pub cycle_kind: String,
    pub cycle_descriptor: String,
    pub original_mass_mg: I,
    pub mass_source: String,
    pub baseline_method: String,
    pub window_k: I,
    pub scan_rate_k_min: R,
    pub gain_mode: GainMode,
}

#[derive(Debug)]
pub struct Acquisition {
    pub cycle_index: u32,
    pub scan_id: String,
    pub history: String,
    /// Optional separate weighing. It never renormalizes a scan.
    pub remaining_mass_mg: Option<I>,
    pub gain_source: String,
    /// Only the time/power integrator is reused. The mass field contains the
    /// original composite mass throughout. This trace never becomes a core card.
    pub trace: CoreDscTrace,
}

#[derive(Debug)]
pub struct Observation {
    pub scan: Acquisition,
    pub heat: DscIntegral,
    /// Heat of the entire coupon still present, including the omitted heat.
    pub total_mj: I,
    /// Q_N/Q_0. The original mass cancels and a shared power calibration cancels.
    pub retention: I,
}

#[derive(Debug)]
pub struct Series {
    pub program: Program,
    /// Ordered by cycle index, always starting with the reference at zero.
    pub observations: Vec<Observation>,
}

fn at(index: u32, mut problem: ScanError) -> ScanError {
    problem.reason = format!("scans.{index}: {}", problem.reason);
    problem
}

/// Evaluate every declared cycle, or refuse the series as a whole. The declared
/// simultaneous bounds on distinct acquisitions are otherwise treated as a box.
pub fn analyze(text: &str) -> Result<Series> {
    let (program, scans) = input::parse(text)?;
    let mut observations: Vec<Observation> = Vec::with_capacity(scans.len());
    let mut identifiers = BTreeSet::new();
    for scan in scans {
        let n = scan.cycle_index;
        if !identifiers.insert(scan.scan_id.clone()) {
            return Err(at(
                n,
                refuse(
                    "FCHEM-ID-MISSING-AXIS",
                    format!("scan_id {:?} is used twice", scan.scan_id),
                    "Provide a distinct acquisition and identifier for each cycle.",
                ),
            ));
        }
        let heat = scan
            .trace
            .integrate(DscBranch::Melting)
            .map_err(|err| at(n, err.into()))?;
        let total_mj = heat
            .full_indicated_mj
            .checked_mul(scan.trace.correction_gain)?;
        // Dividing full_j_per_g intervals would let the original mass take
        // different values in numerator and denominator. Divide areas instead.
        let retention = match observations.first() {
            None => {
                if heat.full_indicated_mj.lo() <= R::ZERO {
                    return Err(at(
                        n,
                        refuse(
                            "FCHEM-PROT-EXTRACT-UNDEFINED",
                            "the initial melting heat may be zero",
                            "Establish strictly positive full heat at cycle zero, including baseline and tail bounds.",
                        ),
                    ));
                }
                I::point(R::ONE)
            }
            Some(first) => match program.gain_mode {
                GainMode::Shared => {
                    if scan.gain_source != first.scan.gain_source
                        || scan.trace.correction_gain != first.scan.trace.correction_gain
                    {
                        return Err(at(
                            n,
                            refuse(
                                "FCHEM-CLM-UNSTATED-UNCERTAINTY",
                                "a shared gain requires the same calibration source and correction range at every cycle",
                                "Supply the common calibration or choose per_scan to bound each gain separately.",
                            ),
                        ));
                    }
                    heat.full_indicated_mj
                        .checked_div(first.heat.full_indicated_mj)?
                }
                GainMode::PerScan => total_mj.checked_div(first.total_mj)?,
            },
        };
        observations.push(Observation {
            scan,
            heat,
            total_mj,
            retention,
        });
    }
    Ok(Series {
        program,
        observations,
    })
}

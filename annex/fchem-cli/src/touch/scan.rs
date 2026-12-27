//! A conditional link between one complete whole-coupon heating scan and a layer.
//! The ramp and retention commands are still on the original mass basis. Here
//! the density and the specific heat both describe the foam at the chosen visit.

use super::{Contact, Given, Layer, Sources, fixed, float, outside, wrong};
use crate::envelope::Refused;
use crate::json::string;
use crate::retention::{gain_mode, interval, problem, read, sign_convention};
use fchem_durability::retention::{Observation, Program, analyze};
use fchem_elements::codec::document_hash;
use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_rung_meso::touch::ScannedLayer;

pub(super) const FILE: &str = "--instantaneous-scan";
pub(super) const CYCLE: &str = "--cycle";
pub(super) const GAIN: &str = "--scan-gain";
pub(super) const MASS: &str = "--scan-mass-mg";
pub(super) const FLAGS: [&str; 4] = [FILE, CYCLE, GAIN, MASS];

pub(super) struct Scan {
    pub layer: ScannedLayer,
    pub record: String,
    start: f64,
    full_kj_m2: f64,
}

fn undefined(what: &str, fix: &str) -> Refused {
    Refused::typed("FCHEM-PROT-EXTRACT-UNDEFINED", what, fix)
}

/// A single declared point of the recorded support. Never silently assign
/// the initial mass to an unweighed coupon after cycling.
fn check_mass(
    p: &Program,
    row: &Observation,
    mass: R,
) -> Result<(&'static str, Option<I>), Refused> {
    let (basis, support) = if row.scan.cycle_index == 0 {
        ("original", Some(p.original_mass_mg))
    } else if let Some(bounds) = row.scan.remaining_mass_mg {
        ("remaining", Some(bounds))
    } else {
        ("assumed", None)
    };
    if mass < R::new(1, 100)?
        || support.is_some_and(|v| !v.contains(mass))
        || (support.is_none() && mass > p.original_mass_mg.hi())
    {
        let fix = support.map_or_else(
            || "For an unweighed return, specify a retained mass from 0.01 mg up to the original upper bound, or record the weighing in remaining_mass_mg.".to_owned(),
            |v| format!("Give the net composite mass at this visit in mg, within {} to {}.", v.lo(), v.hi()),
        );
        return Err(Refused::typed(
            "FCHEM-PROT-MASS-MISSING",
            format!(
                "{MASS} {mass} does not fit the {basis} mass of scan {}",
                row.scan.scan_id
            ),
            fix,
        ));
    }
    Ok((basis, support))
}

fn curve(
    layer: Layer,
    p: &Program,
    row: &Observation,
    gain: R,
    mass: R,
) -> Result<(ScannedLayer, R), Refused> {
    let allowed = row.scan.trace.correction_gain;
    if !allowed.contains(gain) || gain <= R::ZERO {
        return Err(undefined(
            "the selected power correction lies outside this scan's calibration",
            &format!(
                "Set {GAIN} within {} to {} (true power divided by indicated power).",
                allowed.lo(),
                allowed.hi()
            ),
        ));
    }
    let powers = row
        .heating_power_mw()
        .map_err(|e| problem(&row.scan.scan_id, e))?;
    let heat = row.heat.trapezoid_mj;
    if row.heat.full_indicated_mj != I::point(heat) {
        return Err(undefined(
            "the temperature of the omitted heat is unknown",
            "Extend the scan over the entire isolated event and establish zero omitted heat at both ends.",
        ));
    }
    if heat <= R::ZERO {
        return Err(undefined(
            "the scan has no positive heating area",
            "Use the plain layer for a zero-signal scenario, or measure a complete positive heating response.",
        ));
    }
    let j_g = heat.checked_mul(gain)?.checked_div(mass)?;
    if j_g > R::integer(3000) {
        return Err(outside(
            format!("the whole coupon exceeds 3000 J/g ({j_g} J/g)"),
            "Check net mass in mg, power in mW and the gain direction.".to_owned(),
        ));
    }
    let start = p.window_k.lo().checked_sub(R::new(27315, 100)?)?;
    let rate = p.scan_rate_k_min.checked_div(R::integer(60))?;
    let mut knots = Vec::with_capacity(powers.len());
    for (time, power) in powers {
        let t = start.checked_add(time.checked_mul(rate)?)?;
        // mW / (K/s) / mg = J/(g K). Convert once to J/(kg K).
        let excess = power
            .checked_mul(gain)?
            .checked_div(rate)?
            .checked_div(mass)?;
        knots.push((float(t), 1000.0 * float(excess)));
    }
    let scanned = ScannedLayer::new(layer, &knots).map_err(|reason| {
        undefined(
            reason,
            "Check the trace, acquisition interval, units and temperature resolution.",
        )
    })?;
    let expected = 1000.0 * float(j_g);
    if (scanned.transition_heat_j_kg() - expected).abs() > 1e-9 * expected {
        return Err(undefined(
            "the heating curve loses area at working precision",
            "Resolve the sample spacing and temperature scale before using this scan for contact.",
        ));
    }
    Ok((scanned, j_g))
}

impl Scan {
    pub fn from_args(
        given: &Given<'_>,
        sources: &Sources,
        layer: Layer,
        contact: &Contact,
    ) -> Result<Option<Self>, Refused> {
        let [file] = given.words(FILE) else {
            return Ok(None);
        };
        let [index] = given.words(CYCLE) else {
            return Err(wrong(format!("supply {CYCLE} as in the cycling record")));
        };
        let cycle = index
            .parse::<u32>()
            .ok()
            .filter(|n| n.to_string() == *index)
            .ok_or_else(|| {
                wrong(format!(
                    "{CYCLE} requires a nonnegative index without leading zeros"
                ))
            })?;
        let gain = given.number(GAIN, 0)?.value;
        let mass = given.number(MASS, 0)?.value;
        let text = read(file, sources)?;
        let series = analyze(text).map_err(|e| problem(file, e))?;
        let p = &series.program;
        let row = series
            .observations
            .iter()
            .find(|row| row.scan.cycle_index == cycle)
            .ok_or_else(|| {
                Refused::typed(
                    "FCHEM-ID-MISSING-AXIS",
                    format!("{file} has no heating scan at cycle {cycle}"),
                    "Give an index from [scans.N] or acquire the missing visit.",
                )
            })?;
        let (basis, bounds) = check_mass(p, row, mass)?;
        let (scanned, j_g) = curve(layer, p, row, gain, mass)?;
        let start = scanned.transition_share(contact.start_c);
        let end = scanned.transition_share(contact.skin_c);
        let full_kj_m2 = float(j_g) * layer.density_kg_m3 * layer.thickness_m;
        let record = format!(
            concat!(
                r#","scan":{{"input_blake3":"b3:{}","origin":{},"specimen":{},"capsule_state":{},"#,
                r#""cycle_index":{},"scan_id":{},"history":{},"scan_rate_k_min":"{}","window_k":{},"#,
                r#""sign_convention":"{}","baseline_method":{},"reduction_source":{},"#,
                r#""gain_mode":"{}","gain_source":{},"recorded_mass_source":{},"#,
                r#""gain":"{}","gain_support":{},"mass_mg":"{}","mass_basis":"{}","mass_support_mg":{},"#,
                r#""original_mass_mg":{},"heat_j_g_current":"{}","start_share":{},"skin_share":{},"#,
                r#""available_kj_m2":{},"assumption":"instantaneous heating","source_documents_verified":false}}"#,
            ),
            document_hash(text.as_bytes()).to_hex(),
            string(&p.origin),
            string(&p.specimen),
            string(&p.capsule_state),
            cycle,
            string(&row.scan.scan_id),
            string(&row.scan.history),
            p.scan_rate_k_min,
            interval(p.window_k),
            sign_convention(row),
            string(&p.baseline_method),
            string(&row.scan.trace.reduction_source),
            gain_mode(p.gain_mode),
            string(&row.scan.gain_source),
            string(&p.mass_source),
            gain,
            interval(row.scan.trace.correction_gain),
            mass,
            basis,
            bounds.map_or_else(|| "null".to_owned(), interval),
            interval(p.original_mass_mg),
            j_g,
            start,
            end,
            fixed(full_kj_m2 * (end - start), 4)
        );
        Ok(Some(Self {
            layer: scanned,
            record,
            start,
            full_kj_m2,
        }))
    }

    pub fn fields(&self, plain_j_m2: f64, used: f64) -> String {
        format!(
            r#""if_no_scan_kj_m2":{},"scan_heat_share":{},"scan_uptake_kj_m2":{},"#,
            fixed(plain_j_m2 / 1000.0, 4),
            fixed(used, 6),
            fixed(self.full_kj_m2 * (used - self.start), 4),
        )
    }
}

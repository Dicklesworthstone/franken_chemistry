//! Put one binary recipe through both heating paths with the same foam.
use super::{Given, LIMITATIONS, Number, Pcm, Question, budget, error, fixed, wrong};
use crate::envelope::{Outcome, Refused};
use crate::{json, melt_window};
use fchem_elements::{Rational, RationalInterval};
use fchem_rung_meso::melt_window::{Component, Window};
use fchem_rung_meso::touch::{Answer, CoreLayer, PairContact};
use fchem_rung_network::digits;

pub(super) const RECIPE: &str = "--ideal-pair";
pub(super) const FIRST: &str = "--first";
pub(super) const SECOND: &str = "--second";
pub(super) const FLAGS: [&str; 3] = [RECIPE, FIRST, SECOND];

const LIMITS: &[&str] = &[
    LIMITATIONS[0],
    LIMITATIONS[1],
    LIMITATIONS[2],
    "The same two masses form one ideal liquid or melt separately. Pure crystals, fixed pressure, instantaneous equilibrium and constant sensible heat capacity. No mixing heat, shell change, kinetics, cooling or recharge.",
    "Fusion shares weight each component by its heat. They include the starting state. Uptake counts only the change during this contact.",
    "Gain is pooled minus separate total heat. The grid comparison leaves overlapping estimates unresolved. Errors estimate cell and time step effects on total heat and flow. They exclude fusion partition, input and model uncertainty.",
    "Compare matched heating scans and contact heat measurements at the stated times and pressure.",
    LIMITATIONS[5],
];

fn local_usage(refusal: Refused) -> Refused {
    if refusal.exit == 1 {
        wrong(refusal.what)
    } else {
        refusal
    }
}

fn feed<'a>(
    given: &'a Given<'_>,
    key: &str,
    units: &mut melt_window::PairUnits,
) -> Result<(&'a str, Component), Refused> {
    let fields: &[&str; 4] = given
        .words(key)
        .try_into()
        .map_err(|_| wrong(format!("{key} needs four values")))?;
    units.component(key, fields).map_err(local_usage)
}

fn kelvin(t: Number<'_>) -> Result<Rational, Refused> {
    t.value
        .checked_add(Rational::new(27315, 100)?)
        .map_err(Refused::from)
}

fn kj(joules: f64) -> String {
    fixed(joules / 1000.0, 6)
}

fn basis(arm: &CoreLayer) -> String {
    format!(
        r#"{{"start_share":{},"skin_share":{},"available_kj_m2":{}}}"#,
        fixed(arm.initial_share(), 10),
        fixed(arm.final_share(), 10),
        kj(arm.capacity_j_m2() * (arm.final_share() - arm.initial_share()))
    )
}

fn reading(arm: &CoreLayer, found: &Answer, resistance: f64) -> String {
    let m = &found.moment;
    format!(
        r#"{{"heat_kj_m2":{},"numerical_error_kj_m2":{},"fusion_heat_share":{},"fusion_uptake_kj_m2":{},"heat_flow_w_m2":{},"heat_flow_error_w_m2":{},"surface_c":{},"surface_error_c":{},"cells":{}}}"#,
        kj(m.heat_j_m2),
        error(found.error_j_m2 / 1000.0, 6),
        fixed(m.melted, 10),
        kj(arm.fusion_j_m2(m)),
        fixed(m.flow_w_m2, 5),
        error(found.flow_error_w_m2, 5),
        fixed(m.surface_c, 5),
        error(found.flow_error_w_m2 * resistance, 5),
        found.cells
    )
}

fn row(pair: &PairContact, time: &Number<'_>, resistance: f64) -> Result<String, Refused> {
    let seconds = time.float();
    let pooled = pair.pooled.after(seconds).ok_or_else(|| budget(time))?;
    let separate = pair.separate.after(seconds).ok_or_else(|| budget(time))?;
    let gain = pooled.moment.heat_j_m2 - separate.moment.heat_j_m2;
    let uncertainty = pooled.error_j_m2 + separate.error_j_m2;
    // Allow for rounding both heat values and both error estimates on display.
    let comparison = if gain.abs() <= uncertainty + 0.005 {
        "unresolved"
    } else if gain > 0.0 {
        "pooled-higher"
    } else {
        "separate-higher"
    };
    Ok(format!(
        r#"{{"seconds":{seconds},"pooled":{},"separate":{},"gain_kj_m2":{},"gain_error_kj_m2":{},"grid_comparison":"{comparison}"}}"#,
        reading(&pair.pooled, &pooled, resistance),
        reading(&pair.separate, &separate, resistance),
        kj(gain),
        error(uncertainty / 1000.0, 6)
    ))
}

pub(super) fn compare(given: &Given<'_>, asked: &Question<'_>) -> Outcome {
    let mut units = melt_window::PairUnits::default();
    let (a, first) = feed(given, FIRST, &mut units)?;
    let (b, second) = feed(given, SECOND, &mut units)?;
    if a.trim() == b.trim() {
        return Err(wrong(
            "identify the two components by distinct names".to_owned(),
        ));
    }
    let source = melt_window::label(asked.source, "--source").map_err(local_usage)?;
    let first_share = given.number(RECIPE, 0)?.value;
    let loading = Pcm::share(given)?;
    let contact = asked.contact;
    let window = Window {
        first,
        second,
        first_share: RationalInterval::point(first_share),
        cold_k: kelvin(given.number("--start", 0)?)?,
        hot_k: kelvin(given.number("--skin", 0)?)?,
    };
    units.check(super::USAGE)?;
    let pair = PairContact::new(asked.layer(), window, loading, contact.resistance_m2_k_w)
        .map_err(|why| {
            let mut refused = Refused::from(why);
            refused.deciding = Some(melt_window::MEASUREMENT.to_owned());
            refused
        })?;
    let rows = asked
        .seconds
        .iter()
        .map(|time| row(&pair, time, contact.resistance_m2_k_w))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.meso-touch-pair.v1","model":"ideal binary core, one layer, explicit enthalpy steps","colour":"Estimated","admitted":false,"#,
            r#""layer":{{"thickness_mm":{},"conductivity_w_m_k":{},"density_kg_m3":{},"heat_capacity_j_g_k":{}}},"#,
            r#""contact":{{"start_c":{},"skin_c":{},"resistance_m2_k_w":{}}},"source":{},"#,
            r#""pair":{{"first":{},"second":{},"first_share":"{}","core_mass_share":"{}","fusion_capacity_kj_m2":{},"pooled":{},"separate":{}}},"#,
            r#""after":[{}],"most_kj_m2":{{"pooled":{},"separate":{}}},"limitations":{}}}"#
        ),
        asked.thickness_mm,
        asked.conductivity,
        asked.density,
        asked.heat_capacity_j_g_k,
        contact.start_c,
        contact.skin_c,
        contact.resistance_m2_k_w,
        json::string(source),
        melt_window::pure(a, first),
        melt_window::pure(b, second),
        digits(first_share),
        digits(loading),
        kj(pair.pooled.capacity_j_m2()),
        basis(&pair.pooled),
        basis(&pair.separate),
        rows.join(","),
        kj(pair.pooled.most_j_m2()),
        kj(pair.separate.most_j_m2()),
        json::strings(LIMITS)
    ))
}

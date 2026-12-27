//! The commands of this crate: arguments in, one JSON record and an exit code out.
//!
//! `fchem` runs them (`annex/fchem-cli`), and each is also a program of its own under `examples/`.

mod composition;
pub mod coupled_recharge;
pub mod documents;
pub mod dsc;
pub mod film_history;
pub mod film_migration;
pub mod finite_bath_recharge;
pub mod foam;
pub mod foam_thermal;
pub mod j0_foam_recharge;
pub mod j0_thermal;
pub mod json;
#[allow(dead_code)]
#[path = "../../../support/migration.rs"]
mod migration_input;
#[allow(dead_code)]
#[path = "../../../support/network_migration.rs"]
mod network_migration;
pub mod pcm_fixture;
pub mod phase_stability;
pub mod recharge;
pub mod recharge_history;
pub mod recipe_coupled_recharge;
pub mod recipe_film_history;
pub mod recipe_film_migration;
pub mod recipe_foam_recharge;
pub mod recipe_network_migration;
pub mod thermal;
pub mod visco_pcm_b;

pub use fchem_rung_network::cli::bound_pu;
use fchem_rung_network::cli::network_input;

use fchem_elements::{Rational, RationalInterval, Result};
use fchem_rung_network::digits;

use crate::contact::ThermalBody;
use crate::domain;

/// Screen for common unit mismatches at the CLI boundary. These limits apply to the supported inputs.
/// The properties are declared over the whole temperature domain, so test the warm end and refuse
/// only when the entire specific heat or diffusivity interval is outside the supported range.
/// Values that pass may still carry the wrong units. Retain the assumed units in the answer.
pub(crate) fn in_si_units(body: ThermalBody, prefix: &str) -> Result<ThermalBody> {
    let flag = format!("--{prefix}temperature-domain");
    let to = in_kelvin(&flag, body.valid_temperature_k())?.hi();
    let cp = body.cp_j_kg_k().bounds().hi();
    if cp < Rational::integer(50) {
        return Err(domain(
            format!(
                "--{prefix}cp: the upper bound of {} J/(kg K) at {} K is below the 50 J/(kg K) input limit",
                digits(cp),
                digits(to)
            ),
            &in_thousands("J/(g K)", cp, "J/(kg K)"),
        ));
    }
    let fastest = Rational::new(3, 1000)?;
    if to >= Rational::integer(273) && body.diffusivity_m2_s().lo() > fastest {
        let density = body.rho_kg_m3().bounds().lo();
        return Err(domain(
            format!(
                "--{prefix}rho: check the density of {} kg/m³. The diffusivity band is wholly above \
                 the 0.003 m²/s limit for domains reaching 273 K",
                digits(density)
            ),
            &format!(
                "{} Otherwise check --{prefix}k and --{prefix}cp.",
                in_thousands("g/cm³", density, "kg/m³")
            ),
        ));
    }
    Ok(body)
}

/// Screen the effective bulk properties of a polyurethane foam, beyond `in_si_units`. A foam below 1 kg/m³ would be lighter
/// than the air in its own cells, and every PU foam made is above about 6 kg/m³: that is a density in g/cm³. Solid PU
/// conducts 0.2 to 0.3 W/(m K) and paraffin 0.2 to 0.4, so a foam of them above 1 W/(m K) is a conductivity in mW/(m K).
/// As in `in_si_units`, only a band wholly outside is refused.
pub(crate) fn a_foam(body: ThermalBody, prefix: &str) -> Result<ThermalBody> {
    let density = body.rho_kg_m3().bounds().hi();
    if density < Rational::integer(1) {
        return Err(domain(
            format!(
                "--{prefix}rho: a foam of {} kg/m³ would be lighter than the air in its cells",
                digits(density)
            ),
            &in_thousands("g/cm³", density, "kg/m³"),
        ));
    }
    let conductivity = body.k_w_m_k().bounds().lo();
    if conductivity > Rational::integer(1) {
        let watts = conductivity.checked_div(Rational::integer(1000))?;
        return Err(domain(
            format!(
                "--{prefix}k: a foam that conducts {} W/(m K) would conduct better than solid polyurethane or paraffin",
                digits(conductivity)
            ),
            &format!(
                "If the source gives mW/(m K), divide by 1000. {} mW/(m K) is {} W/(m K).",
                digits(conductivity),
                digits(watts)
            ),
        ));
    }
    Ok(body)
}

/// Ask when a range of temperatures lies wholly below 150 K, which is most often in °C. `flag` gave it.
pub(crate) fn in_kelvin(flag: &str, given: RationalInterval) -> Result<RationalInterval> {
    if given.hi() < Rational::integer(150) {
        let zero = Rational::new(27315, 100)?;
        let span = |from: Rational, to: Rational| {
            if from == to {
                digits(from)
            } else {
                format!("{} to {}", digits(from), digits(to))
            }
        };
        let typed = span(given.lo(), given.hi());
        let kelvin = span(given.lo().checked_add(zero)?, given.hi().checked_add(zero)?);
        return Err(domain(
            format!(
                "{flag}: {typed} K lies wholly below 150 K, and this command takes nothing that cold"
            ),
            &format!("Give every temperature in kelvin. {typed} °C is {kelvin} K."),
        ));
    }
    Ok(given)
}

/// Ask when the radius of a capsule is above 1 cm, which is most often in µm or mm. `flag` gave it. Larger capsules of
/// a phase-change material exist, but a foam holds microcapsules.
///
/// The rate of nucleation grows with the volume. Read as metres, 5 µm beside a reference in metres would crystallize a
/// capsule 10^18 times as fast, and the answer would be a full recharge.
pub(crate) fn in_metres(flag: &str, radius: RationalInterval) -> Result<RationalInterval> {
    let large = radius.hi();
    if large > Rational::new(1, 100)? {
        let part = |of: i128| large.checked_div(Rational::integer(of)).map(digits);
        let (typed, from_um, from_mm) = (digits(large), part(1_000_000)?, part(1000)?);
        return Err(domain(
            format!(
                "{flag}: a radius of {typed} m is too large; this command is for capsules up to 0.01 m"
            ),
            &format!(
                "Give every radius in metres. {typed} µm is {from_um} m, and {typed} mm is {from_mm} m."
            ),
        ));
    }
    Ok(radius)
}

/// How a value in the unit of a data sheet is written here.
fn in_thousands(theirs: &str, value: Rational, ours: &str) -> String {
    let example = value.checked_mul(Rational::integer(1000)).map(|thousands| {
        let (value, thousands) = (digits(value), digits(thousands));
        format!(" {value} {theirs} is {thousands} {ours}.")
    });
    format!(
        "If the source gives {theirs}, multiply by 1000.{}",
        example.unwrap_or_default()
    )
}

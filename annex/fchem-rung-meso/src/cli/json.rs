//! Shared sourced-property and thermal-result JSON records.

use super::bound_pu::design::{string, strings};
use super::bound_pu::pu::{origin, quantity};
use fchem_elements::enclosure::Interval;
use fchem_formulation::QuantityInput;
use fchem_rung_meso::conductivity::ConductivityBounds;
use fchem_rung_meso::contact::{ContactResult, ThermalBody};

pub fn sourced_json(input: &QuantityInput, unit: &str) -> String {
    format!(
        r#"{{"quantity":{},"origin":{},"source":{}}}"#,
        quantity(input.bounds(), unit),
        string(origin(input.kind())),
        string(input.source()),
    )
}

pub fn interval_json(value: Interval, unit: &str) -> String {
    format!(
        r#"{{"lo":{},"hi":{},"unit":{}}}"#,
        value.lo(),
        value.hi(),
        string(unit),
    )
}

pub fn conductivity_json(result: &ConductivityBounds) -> String {
    let input = result.input();
    let assumptions = strings(
        [
            "two isotropic phases in three dimensions",
            "phase fraction is by volume",
            "positive constant constituent conductivities",
            "independent declared input supports",
            "no interface resistance, convection, radiation or phase transition",
        ]
        .into_iter(),
    );
    format!(
        concat!(
            r#"{{"schema":"fchem.thermal.v1","ok":true,"operation":"conductivity","authority":"unadmitted","model_status":"Estimated","grants":[],"#,
            r#""scope":"conditional composite model bounds","model":{{"assumptions":{},"enclosure_arithmetic":"checked rational","enclosure_support":"independent input box"}},"#,
            r#""inputs":{{"phase1_k":{},"phase2_k":{},"phase2_volume_fraction":{}}},"#,
            r#""conductivity":{{"wiener_series":{},"hashin_shtrikman_lower":{},"maxwell_phase1_continuous":{},"maxwell_phase2_continuous":{},"hashin_shtrikman_upper":{},"wiener_parallel":{},"hashin_shtrikman_enclosure":{}}}}}"#
        ),
        assumptions,
        sourced_json(input.phase1_k(), "W/(m K)"),
        sourced_json(input.phase2_k(), "W/(m K)"),
        sourced_json(input.phase2_volume_fraction(), "1"),
        quantity(result.wiener_series(), "W/(m K)"),
        quantity(result.hashin_shtrikman_lower(), "W/(m K)"),
        quantity(result.maxwell_phase1_continuous(), "W/(m K)"),
        quantity(result.maxwell_phase2_continuous(), "W/(m K)"),
        quantity(result.hashin_shtrikman_upper(), "W/(m K)"),
        quantity(result.wiener_parallel(), "W/(m K)"),
        quantity(result.enclosure(), "W/(m K)"),
    )
}

pub fn body_json(body: &ThermalBody) -> String {
    format!(
        r#"{{"conductivity":{},"density":{},"sensible_specific_heat":{},"declared_temperature_domain":{}}}"#,
        sourced_json(body.k_w_m_k(), "W/(m K)"),
        sourced_json(body.rho_kg_m3(), "kg/m^3"),
        sourced_json(body.cp_j_kg_k(), "J/(kg K)"),
        quantity(body.valid_temperature_k(), "K"),
    )
}

/// What `in_si_units` cannot find out.
pub(crate) const DENSITIES: &str = "temperatures in K and densities in kg/m^3; a density given in g/cm^3 is found only in a solid that conducts heat well, such as aluminium or steel, and only if the temperature domain reaches 273 K";

/// Single body, with no assumed partner, dwell time or contact response.
pub fn properties_json(body: &ThermalBody) -> String {
    format!(
        concat!(
            r#"{{"schema":"fchem.thermal.v1","ok":true,"operation":"properties","authority":"unadmitted","model_status":"Estimated","grants":[],"#,
            r#""scope":"constant sensible bulk properties over the declared temperature range","admitted":false,"#,
            r#""model":{{"assumptions":{},"independent_input_box":true,"product_prediction":false,"latent_heat_model":false,"duration_forecast":false}},"#,
            r#""inputs":{},"properties":{{"effusivity":{},"diffusivity":{}}}}}"#
        ),
        strings([DENSITIES].into_iter()),
        body_json(body),
        interval_json(body.effusivity(), "W s^(1/2)/(m^2 K)"),
        quantity(body.diffusivity_m2_s(), "m^2/s"),
    )
}

/// Complete standalone diagnostic record, also reusable by a bound recipe command.
pub fn contact_json(result: &ContactResult) -> String {
    let assumptions = strings(
        [
            "homogeneous semi-infinite bodies",
            "constant sensible properties across both initial-temperature supports",
            "perfect thermal contact",
            "independent declared input supports",
            "no phase change, contact resistance, convection, radiation or perfusion",
            DENSITIES,
        ]
        .into_iter(),
    );
    format!(
        concat!(
            r#"{{"schema":"fchem.thermal.v1","ok":true,"operation":"contact","authority":"unadmitted","model_status":"Estimated","grants":[],"#,
            r#""scope":"ideal semi-infinite constant-sensible-property contact diagnostic","admitted":false,"#,
            r#""model":{{"assumptions":{},"product_prediction":false,"latent_heat_model":false,"duration_forecast":false,"heat_sign":"positive from body1 into body2","diffusion_length_convention":"sqrt(alpha*time), a characteristic scale rather than a sharp front"}},"#,
            r#""inputs":{{"body1":{},"body2":{},"temperature1":{},"temperature2":{},"time":{}}},"#,
            r#""properties":{{"body1_effusivity":{},"body2_effusivity":{},"body1_diffusivity":{},"body2_diffusivity":{}}},"#,
            r#""contact":{{"contact_temperature":{},"heat_flux_into_body2":{},"cumulative_heat_into_body2":{},"diffusion_length_body1":{},"diffusion_length_body2":{}}}}}"#
        ),
        assumptions,
        body_json(result.body1()),
        body_json(result.body2()),
        sourced_json(result.temperature1_k(), "K"),
        sourced_json(result.temperature2_k(), "K"),
        sourced_json(result.time_s(), "s"),
        interval_json(result.body1().effusivity(), "W s^(1/2)/(m^2 K)"),
        interval_json(result.body2().effusivity(), "W s^(1/2)/(m^2 K)"),
        quantity(result.body1().diffusivity_m2_s(), "m^2/s"),
        quantity(result.body2().diffusivity_m2_s(), "m^2/s"),
        interval_json(result.contact_temperature_k(), "K"),
        interval_json(result.heat_flux_into_body2_w_m2(), "W/m^2"),
        interval_json(result.cumulative_heat_into_body2_j_m2(), "J/m^2"),
        interval_json(result.penetration_body1_m(), "m"),
        interval_json(result.penetration_body2_m(), "m"),
    )
}

//! Effective bulk foam properties bound to a recipe and selected final article.

use super::json as thermal;

pub use super::foam;

use std::process::ExitCode;

use foam::bound_pu;

use bound_pu::design::{self, CliOutcome, invalid, missing, string, strings, take};
use bound_pu::pu::quantity;
use bound_pu::{set_once, sourced};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::FormulationId;
use fchem_formulation::QuantityInput;
use fchem_rung_meso::contact::ThermalBody;
use fchem_rung_meso::foam::{
    BoundFoamThermal, BulkFoamThermalCard, FoamContactResult, ObservedContactWindow,
};

/// Run this command on the arguments of the process and print its record.
pub fn main() -> ExitCode {
    let result = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", result.output);
    ExitCode::from(result.exit_code)
}

pub fn execute(arguments: &[String]) -> CliOutcome {
    match evaluate(arguments) {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => design::refused(error),
    }
}

#[derive(Default)]
struct BodyOptions {
    k: Option<QuantityInput>,
    rho: Option<QuantityInput>,
    cp: Option<QuantityInput>,
    temperature_domain: Option<RationalInterval>,
}

impl BodyOptions {
    fn parse_field(
        &mut self,
        field: &str,
        arguments: &[String],
        cursor: &mut usize,
        flag: &str,
    ) -> Result<()> {
        if field == "temperature-domain" {
            return set_once(
                &mut self.temperature_domain,
                temperature_domain(arguments, cursor, flag)?,
                flag,
            );
        }
        let target = match field {
            "k" => &mut self.k,
            "rho" => &mut self.rho,
            "cp" => &mut self.cp,
            _ => return Err(invalid(format!("unknown thermal body option {flag:?}"))),
        };
        set_once(target, sourced(take(arguments, cursor, 4, flag)?)?, flag)
    }

    fn build(self, prefix: &str) -> Result<ThermalBody> {
        let body = ThermalBody::new(
            self.k.ok_or_else(|| missing(&format!("--{prefix}-k")))?,
            self.rho
                .ok_or_else(|| missing(&format!("--{prefix}-rho")))?,
            self.cp.ok_or_else(|| missing(&format!("--{prefix}-cp")))?,
            self.temperature_domain
                .ok_or_else(|| missing(&format!("--{prefix}-temperature-domain")))?,
        )?;
        let body = super::in_si_units(body, &format!("{prefix}-"))?;
        // The counterface may be skin or a metal. Only the bulk is a foam.
        if prefix == "bulk" {
            return super::a_foam(body, "bulk-");
        }
        Ok(body)
    }
}

fn temperature_domain(
    arguments: &[String],
    cursor: &mut usize,
    flag: &str,
) -> Result<RationalInterval> {
    let values = take(arguments, cursor, 2, flag)?;
    RationalInterval::new(values[0].parse()?, values[1].parse()?)
}

#[derive(Default)]
struct ObservedOptions {
    time: Option<QuantityInput>,
    foam_temperature: Option<RationalInterval>,
    counterface_temperature: Option<RationalInterval>,
}

impl ObservedOptions {
    fn build(
        &self,
        foam: &BoundFoamThermal,
        query: &ContactQuery,
    ) -> Result<Option<ObservedContactWindow>> {
        match (
            &self.time,
            self.foam_temperature,
            self.counterface_temperature,
        ) {
            (None, None, None) => Ok(None),
            (Some(time), Some(foam_temperature), Some(counterface_temperature)) => {
                ObservedContactWindow::new(
                    foam,
                    &query.counterface,
                    &query.body,
                    time.clone(),
                    foam_temperature,
                    counterface_temperature,
                )
                .map(Some)
            }
            _ => Err(Refusal::new(
                RefusalCode::ScaleSeparation,
                "the observed contact declaration requires its measured time window and both temperature domains",
                "Supply --observed-contact-window, --observed-foam-temperature-domain and --observed-counterface-temperature-domain together, or use the separately labelled ideal diagnostic.",
            )),
        }
    }

    fn json(&self) -> String {
        format!(
            r#"{{"time":{},"foam_temperature_domain":{},"counterface_temperature_domain":{}}}"#,
            self.time
                .as_ref()
                .map_or_else(|| "null".into(), |value| thermal::sourced_json(value, "s")),
            optional_domain(self.foam_temperature),
            optional_domain(self.counterface_temperature),
        )
    }
}

fn optional_domain(value: Option<RationalInterval>) -> String {
    value.map_or_else(|| "null".into(), |value| quantity(value, "K"))
}

#[derive(Default)]
struct ContactOptions {
    requested: bool,
    counterface: Option<String>,
    body: BodyOptions,
    foam_temperature: Option<QuantityInput>,
    counterface_temperature: Option<QuantityInput>,
    time: Option<QuantityInput>,
    observed: ObservedOptions,
}

struct ContactQuery {
    counterface: String,
    body: ThermalBody,
    foam_temperature: QuantityInput,
    counterface_temperature: QuantityInput,
    time: QuantityInput,
    observed: ObservedOptions,
}

impl ContactOptions {
    fn build(self) -> Result<Option<ContactQuery>> {
        if !self.requested {
            return Ok(None);
        }
        Ok(Some(ContactQuery {
            counterface: self.counterface.ok_or_else(|| missing("--counterface"))?,
            body: self.body.build("counterface")?,
            foam_temperature: self
                .foam_temperature
                .ok_or_else(|| missing("--foam-temperature-k"))?,
            counterface_temperature: self
                .counterface_temperature
                .ok_or_else(|| missing("--counterface-temperature-k"))?,
            time: self.time.ok_or_else(|| missing("--contact-time-s"))?,
            observed: self.observed,
        }))
    }
}

struct Options<'a> {
    expected: FormulationId,
    article_point: (Rational, Rational),
    specimen: String,
    body: ThermalBody,
    contact: Option<ContactQuery>,
    foam_arguments: &'a [String],
}

impl<'a> Options<'a> {
    fn parse(arguments: &'a [String]) -> Result<Self> {
        let mut cursor = 0;
        let mut expected = None;
        let mut article_point = None;
        let mut specimen = None;
        let mut body = BodyOptions::default();
        let mut contact = ContactOptions::default();
        let foam_arguments = loop {
            let flag = arguments.get(cursor).ok_or_else(|| missing("--foam"))?;
            cursor += 1;
            match flag.as_str() {
                "--foam" => break &arguments[cursor..],
                "--thermal-expect-formulation" => {
                    let value = &take(arguments, &mut cursor, 1, flag)?[0];
                    set_once(&mut expected, FormulationId::from_display(value)?, flag)?;
                }
                "--article-point" => {
                    let values = take(arguments, &mut cursor, 2, flag)?;
                    set_once(
                        &mut article_point,
                        (values[0].parse()?, values[1].parse()?),
                        flag,
                    )?;
                }
                "--specimen" => {
                    let value = &take(arguments, &mut cursor, 1, flag)?[0];
                    set_once(&mut specimen, value.clone(), flag)?;
                }
                "--counterface" => {
                    contact.requested = true;
                    let value = &take(arguments, &mut cursor, 1, flag)?[0];
                    set_once(&mut contact.counterface, value.clone(), flag)?;
                }
                "--foam-temperature-k" | "--counterface-temperature-k" | "--contact-time-s" => {
                    contact.requested = true;
                    let target = match flag.as_str() {
                        "--foam-temperature-k" => &mut contact.foam_temperature,
                        "--counterface-temperature-k" => &mut contact.counterface_temperature,
                        _ => &mut contact.time,
                    };
                    let value = sourced(take(arguments, &mut cursor, 4, flag)?)?;
                    if flag != "--contact-time-s" {
                        super::in_kelvin(flag, value.bounds())?;
                    }
                    set_once(target, value, flag)?;
                }
                "--observed-contact-window" => {
                    contact.requested = true;
                    let values = take(arguments, &mut cursor, 3, flag)?;
                    let window = QuantityInput::measured(
                        RationalInterval::new(values[0].parse()?, values[1].parse()?)?,
                        &values[2],
                    )?;
                    set_once(&mut contact.observed.time, window, flag)?;
                }
                "--observed-foam-temperature-domain"
                | "--observed-counterface-temperature-domain" => {
                    contact.requested = true;
                    let target = if flag == "--observed-foam-temperature-domain" {
                        &mut contact.observed.foam_temperature
                    } else {
                        &mut contact.observed.counterface_temperature
                    };
                    set_once(
                        target,
                        temperature_domain(arguments, &mut cursor, flag)?,
                        flag,
                    )?;
                }
                _ => {
                    if let Some(field) = flag.strip_prefix("--bulk-") {
                        body.parse_field(field, arguments, &mut cursor, flag)?;
                    } else if let Some(field) = flag.strip_prefix("--counterface-") {
                        contact.requested = true;
                        contact
                            .body
                            .parse_field(field, arguments, &mut cursor, flag)?;
                    } else {
                        return Err(invalid(format!("unknown foam thermal option {flag:?}")));
                    }
                }
            }
        };
        Ok(Self {
            expected: expected.ok_or_else(|| missing("--thermal-expect-formulation"))?,
            article_point: article_point.ok_or_else(|| missing("--article-point"))?,
            specimen: specimen.ok_or_else(|| missing("--specimen"))?,
            body: body.build("bulk")?,
            contact: contact.build()?,
            foam_arguments,
        })
    }
}

fn evaluate(arguments: &[String]) -> Result<String> {
    design::bounded_arguments(arguments)?;
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return Ok(help_json());
    }
    let options = Options::parse(arguments)?;
    let compiled = foam::compile_with_composition(options.foam_arguments)?;
    if compiled
        .selected_composition
        .is_some_and(|point| point != options.article_point)
    {
        return Err(Refusal::new(
            RefusalCode::NetworkDomain,
            "the thermal article point differs from the existing foam --point or --reaction-point selection",
            "Select the same escaped CO2 mass and capsule core share for the foam record and its thermal property card.",
        ));
    }
    let card = BulkFoamThermalCard::new(
        options.expected,
        options.article_point.0,
        options.article_point.1,
        options.specimen,
        options.body,
    )?;
    let bound = BoundFoamThermal::from_foam(&compiled.composition, card)?;
    let (contact_inputs, ideal_contact, observed_contact) =
        contact_outputs(&bound, options.contact);
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.foam-thermal.v1","ok":true,"authority":"unadmitted","model_status":"Estimated","grants":[],"#,
            r#""scope":"conditional effective bulk foam thermal properties and ideal contact diagnostics","binding_scope":"formulation, selected final composition and caller-declared specimen/state","#,
            r#""foam":{},"thermal_card":{},"selected_article":{},"implied_bulk_volume":{},"contact_inputs":{},"ideal_contact":{},"observed_contact":{},"assumptions":{}}}"#
        ),
        compiled.output,
        card_json(bound.card()),
        article_json(&bound),
        volume_json(&bound),
        contact_inputs,
        ideal_contact,
        observed_contact,
        strings([thermal::DENSITIES].into_iter()),
    ))
}

fn card_json(card: &BulkFoamThermalCard) -> String {
    format!(
        concat!(
            r#"{{"expected_formulation":{},"specimen":{},"property_basis":"effective bulk foam","sensible_heat_capacity":"excludes latent heat","#,
            r#""article_point":{{"escaped_co2_g":"{}","core_share":"{}"}},"body":{},"derived":{{"effusivity":{},"diffusivity":{}}}}}"#
        ),
        string(&card.expected_formulation().display()),
        string(card.specimen_state()),
        card.escaped_co2_mass_g(),
        card.capsule_core_share(),
        thermal::body_json(card.thermal_body()),
        thermal::interval_json(card.thermal_body().effusivity(), "W s^(1/2)/(m^2 K)"),
        quantity(card.thermal_body().diffusivity_m2_s(), "m^2/s"),
    )
}

fn article_json(bound: &BoundFoamThermal) -> String {
    let article = bound.realization();
    format!(
        concat!(
            r#"{{"basis":"final-after-co2","selection_status":"declared point on original joint support","#,
            r#""escaped_co2_g":"{}","capsule_core_share":"{}","final_mass_g":"{}","core_mass_g":"{}","shell_mass_g":"{}","matrix_mass_g":"{}","#,
            r#""capsule_fraction":"{}","core_fraction":"{}","shell_fraction":"{}","matrix_fraction":"{}"}}"#
        ),
        bound.card().escaped_co2_mass_g(),
        bound.card().capsule_core_share(),
        article.final_mass_g,
        article.core_mass_g,
        article.shell_mass_g,
        article.matrix_mass_g,
        article.capsule_fraction,
        article.core_fraction,
        article.shell_fraction,
        article.matrix_fraction,
    )
}

fn volume_json(bound: &BoundFoamThermal) -> String {
    format!(
        r#"{{"quantity":{},"expression":"selected final article mass in kg divided by effective bulk density","mass_source":"selected article from the nested foam composition","density":{}}}"#,
        quantity(bound.implied_bulk_volume_m3(), "m^3"),
        thermal::sourced_json(bound.card().thermal_body().rho_kg_m3(), "kg/m^3"),
    )
}

fn contact_outputs(
    bound: &BoundFoamThermal,
    query: Option<ContactQuery>,
) -> (String, String, String) {
    let Some(query) = query else {
        let absent = r#"{"status":"absent","reason":"no contact query supplied"}"#.to_owned();
        return ("null".into(), absent.clone(), absent);
    };
    let inputs = format!(
        r#"{{"counterface":{},"counterface_body":{},"foam_temperature":{},"counterface_temperature":{},"time":{},"observed_declaration":{}}}"#,
        string(&query.counterface),
        thermal::body_json(&query.body),
        thermal::sourced_json(&query.foam_temperature, "K"),
        thermal::sourced_json(&query.counterface_temperature, "K"),
        thermal::sourced_json(&query.time, "s"),
        query.observed.json(),
    );
    let ideal = bound.ideal_contact_diagnostic(
        &query.counterface,
        &query.body,
        query.foam_temperature.clone(),
        query.counterface_temperature.clone(),
        query.time.clone(),
    );
    let observed = query.observed.build(bound, &query).and_then(|window| {
        bound.contact_in_observed_window(
            &query.counterface,
            &query.body,
            query.foam_temperature.clone(),
            query.counterface_temperature.clone(),
            query.time.clone(),
            window.as_ref(),
        )
    });
    (
        inputs,
        contact_result_json(ideal, false),
        contact_result_json(observed, true),
    )
}

fn contact_result_json(result: Result<FoamContactResult>, observed: bool) -> String {
    match result {
        Ok(result) => {
            let window = result
                .observed_window()
                .map_or_else(|| "null".into(), observed_json);
            if observed {
                let cumulative = if result.cumulative_history_in_observed_window() {
                    format!(
                        r#"{{"status":"estimated","quantity":{},"history":"contact start through queried time"}}"#,
                        thermal::interval_json(
                            result.contact().cumulative_heat_into_body2_j_m2(),
                            "J/m^2",
                        ),
                    )
                } else {
                    r#"{"status":"absent","reason":"observed window does not cover contact start through the queried time"}"#.into()
                };
                format!(
                    concat!(
                        r#"{{"status":"estimated","admitted":false,"counterface":{},"foam_specimen":{},"body_mapping":{{"body1":"counterface","body2":"foam"}},"observed_domain_checked":true,"observed_window":{},"#,
                        r#""instantaneous":{{"scope":"instantaneous ideal model quantities within the caller-declared measured time window","contact_temperature":{},"heat_flux_into_foam":{},"time":{}}},"cumulative_heat_into_foam":{}}}"#
                    ),
                    string(result.counterface_state()),
                    string(result.foam().card().specimen_state()),
                    window,
                    thermal::interval_json(result.contact().contact_temperature_k(), "K"),
                    thermal::interval_json(result.contact().heat_flux_into_body2_w_m2(), "W/m^2"),
                    thermal::sourced_json(result.contact().time_s(), "s"),
                    cumulative,
                )
            } else {
                format!(
                    r#"{{"status":"estimated","admitted":false,"counterface":{},"foam_specimen":{},"body_mapping":{{"body1":"counterface","body2":"foam"}},"observed_domain_checked":false,"observed_window":{},"diagnostic":{}}}"#,
                    string(result.counterface_state()),
                    string(result.foam().card().specimen_state()),
                    window,
                    thermal::contact_json(result.contact()),
                )
            }
        }
        Err(error) => format!(
            r#"{{"status":"refused","code":{},"reason":{},"next_actions":{}}}"#,
            string(error.code.as_str()),
            string(&error.reason),
            strings(error.next_actions.iter().map(String::as_str)),
        ),
    }
}

fn observed_json(window: &ObservedContactWindow) -> String {
    format!(
        r#"{{"scope":"caller-declared measured window; no authenticated record or model admission","foam_card":{},"selected_article":{},"counterface":{},"counterface_body":{},"time":{},"foam_temperature_domain":{},"counterface_temperature_domain":{}}}"#,
        card_json(window.foam_card()),
        article_json(window.bound_foam()),
        string(window.counterface_state()),
        thermal::body_json(window.counterface_body()),
        thermal::sourced_json(window.measured_time_s(), "s"),
        quantity(window.foam_temperature_window_k(), "K"),
        quantity(window.counterface_temperature_window_k(), "K"),
    )
}

fn help_json() -> String {
    let flags = strings(
        [
            "--thermal-expect-formulation FULL_ID (recipe identity for the effective bulk property declarations)",
            "--article-point ESCAPED_CO2_G CAPSULE_CORE_SHARE (one feasible final-after-co2 composition; must match any nested foam point)",
            "--specimen LABEL (caller-declared final foam specimen and state)",
            "--bulk-k LOW HIGH KIND SOURCE (effective BULK foam conductivity, W/(m K))",
            "--bulk-rho LOW HIGH KIND SOURCE (effective BULK foam density, kg/m^3)",
            "--bulk-cp LOW HIGH KIND SOURCE (effective BULK foam sensible specific heat, J/(kg K), excluding latent heat)",
            "--bulk-temperature-domain LOW HIGH (K; declared validity of all three bulk properties)",
            "Optional complete contact bundle:",
            "--counterface LABEL",
            "--counterface-k LOW HIGH KIND SOURCE (W/(m K))",
            "--counterface-rho LOW HIGH KIND SOURCE (kg/m^3)",
            "--counterface-cp LOW HIGH KIND SOURCE (sensible J/(kg K))",
            "--counterface-temperature-domain LOW HIGH (K)",
            "--foam-temperature-k LOW HIGH KIND SOURCE (K)",
            "--counterface-temperature-k LOW HIGH KIND SOURCE (K)",
            "--contact-time-s LOW HIGH KIND SOURCE (strictly positive seconds)",
            "Optional complete observed-domain declaration:",
            "--observed-contact-window LOW HIGH SOURCE (caller-declared measured time support, s)",
            "--observed-foam-temperature-domain LOW HIGH (K)",
            "--observed-counterface-temperature-domain LOW HIGH (K)",
            "--foam FOAM_ARGUMENTS (all existing foam arguments follow, including --bound-pu and --design)",
        ]
        .into_iter(),
    );
    format!(
        r#"{{"schema":"fchem.foam-thermal.help.v1","flags":{},"source_kinds":["specification","measurement","illustrative"],"scope":"effective bulk properties must be supplied for the selected specimen/state; condensed matrix/capsule mixing values are not bulk foam properties; ideal sensible contact remains a diagnostic and latent capacity remains separate","foam":{}}}"#,
        flags,
        foam::help_json(),
    )
}

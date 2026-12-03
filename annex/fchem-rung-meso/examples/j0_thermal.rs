#![forbid(unsafe_code)]

//! Native illustrative recipe-to-foam-to-contact workflow. The typed recipe
//! supplies its identity, and the typed thermal binding checks joint composition.

#[allow(dead_code)]
#[path = "foam_thermal.rs"]
pub(crate) mod thermal_cli;
use thermal_cli::foam;
#[allow(dead_code)]
#[path = "../../fchem-formulation/examples/visco_pcm_b/fixture.rs"]
pub(crate) mod fixture;

use std::collections::BTreeSet;
use std::process::ExitCode;

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fixture::{FoamSettings, Specifications, words};
use foam::bound_pu::design::{self, CliOutcome, invalid, take};

pub(crate) struct Options {
    foam: FoamSettings,
    article_point: (Rational, Rational),
    bulk_k: RationalInterval,
    bulk_rho: RationalInterval,
    bulk_cp: RationalInterval,
    foam_temperature: RationalInterval,
    counterface_temperature: RationalInterval,
    time: RationalInterval,
    temperature_domain: RationalInterval,
    specimen: String,
    counterface: String,
    observed_window: Option<(RationalInterval, String)>,
    observed_foam_domain: Option<RationalInterval>,
    observed_counterface_domain: Option<RationalInterval>,
}

fn point(value: &str) -> Result<RationalInterval> {
    Ok(RationalInterval::point(value.parse()?))
}

impl Options {
    fn defaults() -> Result<Self> {
        let article_point = ("4".parse()?, "0.85".parse()?);
        Ok(Self {
            foam: FoamSettings {
                point: Some(article_point),
                ..FoamSettings::default()
            },
            article_point,
            bulk_k: point("0.035")?,
            bulk_rho: point("50")?,
            bulk_cp: point("1500")?,
            foam_temperature: point("295.15")?,
            counterface_temperature: point("307.15")?,
            time: point("1")?,
            temperature_domain: RationalInterval::new("280".parse()?, "320".parse()?)?,
            specimen: "illustrative §31.6 final foam, selected article".to_owned(),
            counterface: "illustrative constant-property counterface".to_owned(),
            observed_window: None,
            observed_foam_domain: None,
            observed_counterface_domain: None,
        })
    }

    pub(crate) fn parse(arguments: &[String]) -> Result<Self> {
        design::bounded_arguments(arguments)?;
        let mut options = Self::defaults()?;
        let mut cursor = 0;
        let mut seen = BTreeSet::new();
        while cursor < arguments.len() {
            let flag = arguments[cursor].as_str();
            cursor += 1;
            fixture::unique(&mut seen, flag)?;
            match flag {
                "--specs" => {
                    options.foam.specs =
                        Specifications::parse(&take(arguments, &mut cursor, 1, flag)?[0])?
                }
                "--article-point" => {
                    options.article_point = fixture::pair(arguments, &mut cursor, flag)?;
                    options.foam.point = Some(options.article_point);
                }
                "--retained-co2" => {
                    options.foam.retained_co2 = fixture::interval(arguments, &mut cursor, flag)?
                }
                "--bulk-k" => options.bulk_k = fixture::interval(arguments, &mut cursor, flag)?,
                "--bulk-rho" => options.bulk_rho = fixture::interval(arguments, &mut cursor, flag)?,
                "--bulk-cp" => options.bulk_cp = fixture::interval(arguments, &mut cursor, flag)?,
                "--foam-temperature" => {
                    options.foam_temperature = fixture::interval(arguments, &mut cursor, flag)?
                }
                "--counterface-temperature" => {
                    options.counterface_temperature =
                        fixture::interval(arguments, &mut cursor, flag)?
                }
                "--time" => options.time = fixture::interval(arguments, &mut cursor, flag)?,
                "--temperature-domain" => {
                    options.temperature_domain = fixture::domain(arguments, &mut cursor, flag)?
                }
                "--specimen" => {
                    options.specimen = take(arguments, &mut cursor, 1, flag)?[0].clone()
                }
                "--counterface" => {
                    options.counterface = take(arguments, &mut cursor, 1, flag)?[0].clone()
                }
                "--observed-contact-window" => {
                    let values = take(arguments, &mut cursor, 3, flag)?;
                    options.observed_window = Some((
                        RationalInterval::new(values[0].parse()?, values[1].parse()?)?,
                        values[2].clone(),
                    ));
                }
                "--observed-foam-temperature-domain" => {
                    options.observed_foam_domain =
                        Some(fixture::domain(arguments, &mut cursor, flag)?)
                }
                "--observed-counterface-temperature-domain" => {
                    options.observed_counterface_domain =
                        Some(fixture::domain(arguments, &mut cursor, flag)?)
                }
                _ => {
                    return Err(invalid(format!(
                        "unknown illustrative thermal option {flag:?}; use --help"
                    )));
                }
            }
        }
        match (
            &options.observed_window,
            options.observed_foam_domain,
            options.observed_counterface_domain,
        ) {
            (None, None, None) | (Some(_), Some(_), Some(_)) => Ok(options),
            _ => Err(Refusal::new(
                RefusalCode::ScaleSeparation,
                "an observed contact declaration needs its time/source and both observed temperature domains",
                "Supply --observed-contact-window, --observed-foam-temperature-domain and --observed-counterface-temperature-domain together, or omit all three for an ideal diagnostic.",
            )),
        }
    }

    pub(crate) fn thermal_arguments(&self, fixture: &fixture::Fixture) -> Result<Vec<String>> {
        let mut arguments = words(&[
            "--thermal-expect-formulation",
            &fixture.recipe.id()?.display(),
            "--article-point",
            &self.article_point.0.to_string(),
            &self.article_point.1.to_string(),
            "--specimen",
            &self.specimen,
            "--bulk-temperature-domain",
            &self.temperature_domain.lo().to_string(),
            &self.temperature_domain.hi().to_string(),
            "--counterface",
            &self.counterface,
            "--counterface-temperature-domain",
            &self.temperature_domain.lo().to_string(),
            &self.temperature_domain.hi().to_string(),
        ]);
        for (flag, bounds, source) in [
            (
                "--bulk-k",
                self.bulk_k,
                "illustrative effective BULK foam conductivity",
            ),
            (
                "--bulk-rho",
                self.bulk_rho,
                "illustrative effective BULK foam density",
            ),
            (
                "--bulk-cp",
                self.bulk_cp,
                "illustrative BULK sensible specific heat, excluding latent heat",
            ),
            (
                "--counterface-k",
                point("0.5")?,
                "illustrative constant-property counterface conductivity",
            ),
            (
                "--counterface-rho",
                point("1000")?,
                "illustrative counterface density",
            ),
            (
                "--counterface-cp",
                point("4500")?,
                "illustrative counterface sensible specific heat",
            ),
            (
                "--foam-temperature-k",
                self.foam_temperature,
                "declared illustrative foam initial temperature",
            ),
            (
                "--counterface-temperature-k",
                self.counterface_temperature,
                "declared illustrative counterface initial temperature",
            ),
            (
                "--contact-time-s",
                self.time,
                "selected time in the ideal contact diagnostic",
            ),
        ] {
            arguments.extend(words(&[
                flag,
                &bounds.lo().to_string(),
                &bounds.hi().to_string(),
                "illustrative",
                source,
            ]));
        }
        if let (Some((window, source)), Some(foam_domain), Some(counterface_domain)) = (
            &self.observed_window,
            self.observed_foam_domain,
            self.observed_counterface_domain,
        ) {
            arguments.extend(words(&[
                "--observed-contact-window",
                &window.lo().to_string(),
                &window.hi().to_string(),
                source,
                "--observed-foam-temperature-domain",
                &foam_domain.lo().to_string(),
                &foam_domain.hi().to_string(),
                "--observed-counterface-temperature-domain",
                &counterface_domain.lo().to_string(),
                &counterface_domain.hi().to_string(),
            ]));
        }
        arguments.push("--foam".to_owned());
        arguments.extend(fixture.foam_arguments(&self.foam)?);
        Ok(arguments)
    }
}

fn main() -> ExitCode {
    let outcome = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

pub fn execute(arguments: &[String]) -> CliOutcome {
    if let Err(error) = design::bounded_arguments(arguments) {
        return design::refused(error);
    }
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return CliOutcome {
            output: concat!(
                r#"{"schema":"fchem.j0-thermal.help.v1","ok":true,"scope":"illustrative recipe-bound effective bulk foam thermal diagnostic","#,
                r#""options":["--specs nominal|ranged","--article-point ESCAPED_CO2_G CORE_SHARE","--retained-co2 VALUE [HIGH]","--bulk-k VALUE [HIGH]","--bulk-rho VALUE [HIGH]","--bulk-cp VALUE [HIGH]","--foam-temperature VALUE [HIGH]","--counterface-temperature VALUE [HIGH]","--time VALUE [HIGH]","--temperature-domain LOW_K HIGH_K","--specimen LABEL","--counterface LABEL","--observed-contact-window LOW_S HIGH_S SOURCE","--observed-foam-temperature-domain LOW_K HIGH_K","--observed-counterface-temperature-domain LOW_K HIGH_K"],"#,
                r#""defaults":{"specs":"nominal","article_point":["4","0.85"],"retained_co2":"0","bulk_k":"0.035","bulk_rho":"50","bulk_cp":"1500","foam_temperature":"295.15","counterface_temperature":"307.15","time":"1","temperature_domain":["280","320"]},"#,
                r#""notes":["All default properties, temperatures and specimen labels are illustrative.","Identity and selected composition are checked by typed Rust bindings in process.","All three observed declarations are required together; they confer no admission grant.","The default ideal diagnostic succeeds while observed contact lacks its measured window."]}"#,
            ).to_owned(),
            exit_code: 0,
        };
    }
    let prepared =
        Options::parse(arguments).and_then(|options| options.thermal_arguments(&fixture::build()?));
    match prepared {
        Ok(arguments) => thermal_cli::execute(&arguments),
        Err(error) => design::refused(error),
    }
}

//! Bounded, caller-authored specifications for non-gas workbench commands.
//! File locations and display choices never stand in for scientific input identity.

use super::{
    LabError,
    budget::Budget,
    cli::Request,
    engine::{FRANKENSIM_REV, ResultRecord},
    output::{array, digest, number, object, quoted},
};
use crate::{
    mini_json::{JsonValue, parse_json},
    titration::{self, Acid},
};
use std::io::Read;

const MAX_SPEC_BYTES: usize = 65_536;

pub struct Prepared {
    model: PreparedModel,
}

enum PreparedModel {
    Titration(TitrationSpec),
    Liquid(super::liquid_spec::PreparedMix),
    Flash(super::flash_spec::PreparedFlash),
    Cure(super::cure_spec::PreparedCure),
    Bz(super::bz_spec::PreparedBz),
}

#[derive(Clone)]
struct TitrationSpec {
    acid: Acid,
    acid_name: String,
    acid_m: f64,
    acid_ml: f64,
    base_m: f64,
    base_ml: Vec<f64>,
}

pub(super) fn check_keys(value: &JsonValue, allowed: &[&str]) -> Result<(), LabError> {
    let entries = value
        .as_obj()
        .ok_or_else(|| LabError::usage("specification must be a JSON object"))?;
    for (key, _) in entries {
        if !allowed.contains(&key.as_str()) {
            return Err(LabError::usage(format!(
                "unknown specification field {key}"
            )));
        }
    }
    Ok(())
}

pub(super) fn required<'a>(value: &'a JsonValue, key: &str) -> Result<&'a JsonValue, LabError> {
    value
        .get(key)
        .ok_or_else(|| LabError::usage(format!("missing specification field {key}")))
}

pub(super) fn text_field<'a>(value: &'a JsonValue, key: &str) -> Result<&'a str, LabError> {
    required(value, key)?
        .as_str()
        .ok_or_else(|| LabError::usage(format!("{key} must be a string")))
}

pub(super) fn numeric(value: &JsonValue, key: &str) -> Result<f64, LabError> {
    required(value, key)?
        .as_f64()
        .filter(|v| v.is_finite())
        .map(|v| if v == 0.0 { 0.0 } else { v })
        .ok_or_else(|| LabError::usage(format!("{key} must be a finite number")))
}

pub(super) fn numeric_array(
    value: &JsonValue,
    key: &str,
    maximum: usize,
) -> Result<Vec<f64>, LabError> {
    let entries = required(value, key)?
        .as_arr()
        .ok_or_else(|| LabError::usage(format!("{key} must be an array")))?;
    if entries.is_empty() || entries.len() > maximum {
        return Err(LabError::usage(format!(
            "{key} must contain 1..={maximum} numbers"
        )));
    }
    entries
        .iter()
        .map(|entry| {
            entry
                .as_f64()
                .filter(|v| v.is_finite())
                .map(|v| if v == 0.0 { 0.0 } else { v })
                .ok_or_else(|| LabError::usage(format!("{key} must contain finite numbers")))
        })
        .collect()
}

/// Stable full-precision JSON for already bounded parser values. Object order
/// is representational; array order retains the model's declared meaning.
pub(super) fn canonical_json(value: &JsonValue) -> String {
    match value {
        JsonValue::Null => "null".into(),
        JsonValue::Bool(v) => v.to_string(),
        JsonValue::Num(v) => number(if *v == 0.0 { 0.0 } else { *v }),
        JsonValue::Str(v) => quoted(v),
        JsonValue::Arr(v) => array(&v.iter().map(canonical_json).collect::<Vec<_>>()),
        JsonValue::Obj(entries) => {
            let mut fields = entries.iter().collect::<Vec<_>>();
            fields.sort_by(|a, b| a.0.cmp(&b.0));
            object(
                &fields
                    .into_iter()
                    .map(|(k, v)| (k.as_str(), canonical_json(v)))
                    .collect::<Vec<_>>(),
            )
        }
    }
}

fn read_spec(raw: &str) -> Result<JsonValue, LabError> {
    let owned;
    let text = if let Some(path) = raw.strip_prefix('@') {
        if path.is_empty() {
            return Err(LabError::usage("--spec @PATH requires a file path"));
        }
        let mut contents = String::new();
        std::fs::File::open(path)
            .and_then(|file| {
                file.take((MAX_SPEC_BYTES + 1) as u64)
                    .read_to_string(&mut contents)
            })
            .map_err(|error| {
                LabError::new(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!("cannot read specification: {error}"),
                    "Supply inline JSON or a readable UTF-8 file as --spec @PATH.",
                    1,
                )
            })?;
        owned = contents;
        owned.as_str()
    } else {
        raw
    };
    if text.len() > MAX_SPEC_BYTES {
        return Err(LabError::usage("specification exceeds 65536 bytes"));
    }
    parse_json(text).map_err(LabError::usage)
}

pub fn prepare(request: &Request) -> Result<Prepared, LabError> {
    let value = read_spec(
        request
            .spec
            .as_deref()
            .ok_or_else(|| LabError::usage("--spec is required"))?,
    )?;
    match request.command.as_str() {
        "cure" => {
            return Ok(Prepared {
                model: PreparedModel::Cure(super::cure_spec::prepare(&value)?),
            });
        }
        "bz" => {
            return Ok(Prepared {
                model: PreparedModel::Bz(super::bz_spec::prepare(&value)?),
            });
        }
        "mix" => {
            return Ok(Prepared {
                model: PreparedModel::Liquid(super::liquid_spec::prepare(&value)?),
            });
        }
        "flash" => {
            return Ok(Prepared {
                model: PreparedModel::Flash(super::flash_spec::prepare(&value)?),
            });
        }
        "titrate" => {}
        _ => return Err(LabError::usage("unsupported specification command")),
    }
    check_keys(
        &value,
        &[
            "schema",
            "acid",
            "acid_m",
            "acid_ml",
            "base_m",
            "base_ml",
            "temperature_k",
        ],
    )?;
    if text_field(&value, "schema")? != "r003.titrate.v1" {
        return Err(LabError::usage("schema must be r003.titrate.v1"));
    }
    let acid_name = text_field(&value, "acid")?.to_owned();
    let acid = match acid_name.as_str() {
        "acetate" => Acid::Acetic,
        "carbonate" => Acid::Carbonic,
        "phosphate" => Acid::Phosphoric,
        _ => {
            return Err(LabError::usage(
                "acid must be acetate, carbonate or phosphate",
            ));
        }
    };
    if value.get("temperature_k").is_some() && numeric(&value, "temperature_k")? != 298.15 {
        return Err(LabError::new(
            "FCHEM-CLM-OUT-OF-REGIME",
            "the pinned aqueous constants support only 298.15 K",
            "Use 298.15 K or supply a separately supported temperature-dependent activity model.",
            2,
        ));
    }
    let mut spec = TitrationSpec {
        acid,
        acid_name,
        acid_m: numeric(&value, "acid_m")?,
        acid_ml: numeric(&value, "acid_ml")?,
        base_m: numeric(&value, "base_m")?,
        base_ml: numeric_array(&value, "base_ml", 1001)?,
    };
    if spec.acid_m < 0.0
        || spec.base_m < 0.0
        || spec.acid_ml <= 0.0
        || spec
            .base_ml
            .iter()
            .any(|v| *v < 0.0 || !(spec.acid_ml + v).is_finite())
    {
        return Err(LabError::physics(
            "stocks and titrant volumes must be nonnegative, acid volume positive, and total volumes finite",
        ));
    }
    spec.base_ml.sort_by(f64::total_cmp);
    if spec.base_ml.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(LabError::usage("base_ml contains a duplicate volume"));
    }
    Ok(Prepared {
        model: PreparedModel::Titration(spec),
    })
}

impl Prepared {
    pub fn input_digest(&self, request: &Request) -> String {
        let spec = match &self.model {
            PreparedModel::Titration(spec) => spec,
            PreparedModel::Liquid(prepared) => {
                return specification_digest(request, &prepared.canonical);
            }
            PreparedModel::Flash(prepared) => {
                return specification_digest(request, &prepared.canonical);
            }
            PreparedModel::Cure(prepared) => {
                return specification_digest(request, &prepared.canonical);
            }
            PreparedModel::Bz(prepared) => {
                return specification_digest(request, &prepared.canonical);
            }
        };
        let canonical = object(&[
            ("schema", quoted("r003-lab-spec-input.v1")),
            ("command", quoted(&request.command)),
            ("frankensim_rev", quoted(FRANKENSIM_REV)),
            ("model", quoted("closed-ideal-aqueous-naoh-25C-v1")),
            ("acid", quoted(&spec.acid_name)),
            ("acid_m", number(spec.acid_m)),
            ("acid_ml", number(spec.acid_ml)),
            ("base_m", number(spec.base_m)),
            (
                "base_ml",
                array(&spec.base_ml.iter().copied().map(number).collect::<Vec<_>>()),
            ),
            ("temperature_k", number(298.15)),
            (
                "pka",
                array(
                    &spec
                        .acid
                        .pka()
                        .iter()
                        .copied()
                        .map(number)
                        .collect::<Vec<_>>(),
                ),
            ),
            ("pkw", number(titration::PKW)),
            ("ph_bracket", array(&[number(0.0), number(14.0)])),
            ("maximum_iterations_per_point", "100".into()),
            ("charge_tolerance_m", number(1e-14)),
            ("ionic_strength_limit_m", number(0.05)),
            ("wall_s", request.wall_s.to_string()),
        ]);
        digest(canonical.as_bytes())
    }

    pub fn run(&self, budget: &Budget) -> Result<ResultRecord, LabError> {
        let spec = match &self.model {
            PreparedModel::Titration(spec) => spec,
            PreparedModel::Liquid(prepared) => return prepared.run(budget),
            PreparedModel::Flash(prepared) => return prepared.run(budget),
            PreparedModel::Cure(prepared) => return prepared.run(budget),
            PreparedModel::Bz(prepared) => return prepared.run(budget),
        };
        let mut points = Vec::with_capacity(spec.base_ml.len());
        let mut maximum_charge = 0.0_f64;
        let mut maximum_acid_balance = 0.0_f64;
        let mut maximum_ionic_strength = 0.0_f64;
        let mut rows = vec![
            (
                "Model".into(),
                "Closed ideal aqueous solution at 298.15 K".into(),
            ),
            ("Acid family".into(), spec.acid_name.clone()),
            (
                "Titrant".into(),
                "Fully dissociated NaOH; additive volumes".into(),
            ),
            ("Base mL / pH / ionic strength mol/L".into(), String::new()),
        ];
        for base_ml in &spec.base_ml {
            budget.check()?;
            let point =
                titration::titrate(spec.acid, spec.acid_m, spec.acid_ml, spec.base_m, *base_ml)
                    .map_err(|error| {
                        let code = match error {
                            titration::Refusal::ChargeBalance => "FCHEM-NUM-SOLVER-FAILURE",
                            _ => "FCHEM-CLM-OUT-OF-REGIME",
                        };
                        LabError::new(
                            code,
                            format!("at {base_ml} mL NaOH: {}", error.message()),
                            error.message(),
                            2,
                        )
                    })?;
            let scale = spec.acid_ml.max(*base_ml);
            let acid_fraction = (spec.acid_ml / scale) / (spec.acid_ml / scale + *base_ml / scale);
            let total_acid_m = spec.acid_m * acid_fraction;
            let acid_balance = point.acid_species_m.iter().sum::<f64>() - total_acid_m;
            if !acid_balance.is_finite() || acid_balance.abs() > 1e-14 {
                return Err(LabError::new(
                    "FCHEM-ID-COMPOSITION-UNCLOSED",
                    "aqueous acid inventory does not close",
                    "Resolve the concentration balance before interpreting the pH curve.",
                    2,
                ));
            }
            maximum_charge = maximum_charge.max(point.residual_m.abs());
            maximum_acid_balance = maximum_acid_balance.max(acid_balance.abs());
            maximum_ionic_strength = maximum_ionic_strength.max(point.ionic_strength_m);
            let species = spec
                .acid
                .species()
                .iter()
                .zip(point.acid_species_m)
                .map(|(id, concentration)| {
                    object(&[
                        ("id", quoted(id)),
                        ("concentration_m", number(concentration)),
                    ])
                })
                .collect::<Vec<_>>();
            points.push(object(&[
                ("base_ml", number(*base_ml)),
                ("total_volume_ml", number(spec.acid_ml + base_ml)),
                ("total_acid_m", number(total_acid_m)),
                ("ph", number(point.ph)),
                ("hydrogen_m", number(point.hydrogen_m)),
                ("hydroxide_m", number(point.hydroxide_m)),
                ("sodium_m", number(point.sodium_m)),
                ("acid_species", array(&species)),
                ("ionic_strength_m", number(point.ionic_strength_m)),
                ("charge_residual_m", number(point.residual_m)),
                ("acid_inventory_residual_m", number(acid_balance)),
            ]));
            rows.push((
                format!("{base_ml:.6}"),
                format!("{:.9} / {:.9}", point.ph, point.ionic_strength_m),
            ));
        }
        let conservation = object(&[
            (
                "maximum_absolute_charge_residual_m",
                object(&[
                    ("value", number(maximum_charge)),
                    ("unit", quoted("mol/L")),
                    ("tolerance", number(1e-14)),
                ]),
            ),
            (
                "maximum_absolute_acid_inventory_residual_m",
                object(&[
                    ("value", number(maximum_acid_balance)),
                    ("unit", quoted("mol/L")),
                    ("tolerance", number(1e-14)),
                ]),
            ),
        ]);
        let payload = object(&[
            ("model", quoted("closed ideal aqueous acid/NaOH titration")),
            ("acid", quoted(&spec.acid_name)),
            ("temperature_k", number(298.15)),
            ("acid_stock_m", number(spec.acid_m)),
            ("acid_volume_ml", number(spec.acid_ml)),
            ("naoh_stock_m", number(spec.base_m)),
            (
                "pka",
                array(
                    &spec
                        .acid
                        .pka()
                        .iter()
                        .copied()
                        .map(number)
                        .collect::<Vec<_>>(),
                ),
            ),
            ("pkw", number(titration::PKW)),
            (
                "parameter_provenance",
                quoted(match spec.acid {
                    Acid::Acetic => {
                        "Chemistry LibreTexts, E1 Acid Dissociation Constants at 25 C; pKa 4.756; probe source-pinned pKw 13.997"
                    }
                    Acid::Carbonic => {
                        "Loeppert and Suarez, Carbonate and Gypsum, p. 468; apparent CO2* pKa 6.35 and 10.33; closed inorganic carbon; source-pinned pKw 13.997"
                    }
                    Acid::Phosphoric => {
                        "FW-52.07 source-pinned 25 C pKa 2.148, 7.198, 12.319 and pKw 13.997"
                    }
                }),
            ),
            (
                "scope",
                quoted(
                    "Ideal activities; fully dissociated NaOH; additive liquid volumes; closed acid inventory; no gas exchange, precipitation, temperature correction or background electrolyte",
                ),
            ),
            ("ionic_strength_limit_m", number(0.05)),
            ("maximum_ionic_strength_m", number(maximum_ionic_strength)),
            (
                "solver",
                object(&[
                    (
                        "method",
                        quoted(
                            "monotone charge-balance bisection to floating-point bracket resolution",
                        ),
                    ),
                    ("ph_bracket", array(&[number(0.0), number(14.0)])),
                    ("maximum_iterations_per_point", "100".into()),
                    ("charge_tolerance_m", number(1e-14)),
                ]),
            ),
            ("points", array(&points)),
        ]);
        Ok(ResultRecord {
            payload,
            conservation,
            rows,
            svg: None,
        })
    }
}

fn specification_digest(request: &Request, canonical: &str) -> String {
    digest(
        object(&[
            ("schema", quoted("r003-lab-spec-input.v1")),
            ("command", quoted(&request.command)),
            ("frankensim_rev", quoted(FRANKENSIM_REV)),
            ("specification", canonical.into()),
            ("wall_s", request.wall_s.to_string()),
            ("limit_rss_mib", "1024".into()),
            ("limit_cores", "1".into()),
        ])
        .as_bytes(),
    )
}

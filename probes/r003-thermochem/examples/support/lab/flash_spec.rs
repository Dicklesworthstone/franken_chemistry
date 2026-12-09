//! Bounded Peng–Robinson input adapter; thermodynamics remain in the upstream owner.

use super::{
    LabError,
    budget::Budget,
    engine::ResultRecord,
    liquid_spec::{matrix, parameter_source, range},
    output::{array, number, object, quoted, residual},
    spec::{check_keys, numeric, required, text_field},
};
use crate::{
    mini_json::JsonValue,
    phase_flash::{self, FlashComponent, FlashSpec},
};

pub struct PreparedFlash {
    pub spec: FlashSpec,
    pub canonical: String,
    pub pressure_path: Option<crate::phase_path::PressurePathSpec>,
}

fn failure(error: phase_flash::FlashError) -> LabError {
    LabError::new(
        error.code,
        error.what,
        error.fix,
        if error.code == "FCHEM-WK-BUDGET" {
            3
        } else {
            2
        },
    )
}

pub fn prepare(value: &JsonValue) -> Result<PreparedFlash, LabError> {
    check_keys(
        value,
        &[
            "schema",
            "components",
            "temperature_k",
            "pressure_pa",
            "temperature_range_k",
            "pressure_range_pa",
            "binary_interaction",
            "parameter_source",
            "pressure_path",
        ],
    )?;
    if text_field(value, "schema")? != "r003.flash.v1" {
        return Err(LabError::usage("schema must be r003.flash.v1"));
    }
    let items = required(value, "components")?
        .as_arr()
        .ok_or_else(|| LabError::usage("components must be an array"))?;
    if !(1..=16).contains(&items.len()) {
        return Err(LabError::usage("components must contain 1..=16 entries"));
    }
    let mut components = Vec::with_capacity(items.len());
    for item in items {
        check_keys(
            item,
            &[
                "id",
                "mole_fraction",
                "critical_temperature_k",
                "critical_pressure_pa",
                "acentric_factor",
                "molar_mass_kg_mol",
            ],
        )?;
        components.push(FlashComponent {
            id: text_field(item, "id")?.to_owned(),
            mole_fraction: numeric(item, "mole_fraction")?,
            critical_temperature_k: numeric(item, "critical_temperature_k")?,
            critical_pressure_pa: numeric(item, "critical_pressure_pa")?,
            acentric_factor: numeric(item, "acentric_factor")?,
            molar_mass_kg_mol: numeric(item, "molar_mass_kg_mol")?,
        });
    }
    let spec = FlashSpec {
        components,
        temperature_k: numeric(value, "temperature_k")?,
        pressure_pa: numeric(value, "pressure_pa")?,
        temperature_range_k: range(value, "temperature_range_k")?,
        pressure_range_pa: range(value, "pressure_range_pa")?,
        binary_interaction: matrix(value, "binary_interaction", items.len())?,
        parameter_source: parameter_source(value)?,
    }
    .canonicalized()
    .map_err(failure)?;
    let pressure_path = value
        .get("pressure_path")
        .map(|path| super::phase_path_spec::prepare(path, &spec))
        .transpose()?;
    let canonical = match &pressure_path {
        Some(path) => path.canonical_json().map_err(failure)?,
        None => spec.canonical_json().map_err(failure)?,
    };
    Ok(PreparedFlash {
        spec,
        canonical,
        pressure_path,
    })
}

impl PreparedFlash {
    pub fn run(&self, budget: &Budget) -> Result<ResultRecord, LabError> {
        budget.check()?;
        if let Some(path) = &self.pressure_path {
            return super::phase_path_spec::run(path, &self.canonical, budget);
        }
        let report = phase_flash::evaluate(&self.spec, || budget.cancelled()).map_err(failure)?;
        budget.check()?;
        let analysis = report.to_json();
        let parsed = crate::mini_json::parse_json(&analysis).map_err(|error| {
            LabError::new(
                "FCHEM-NUM-NONFINITE",
                error,
                "Resolve the nonrepresentable phase diagnostic before interpreting it.",
                2,
            )
        })?;
        let controls = required(required(&parsed, "input")?, "solver_controls")?;
        let tolerance = numeric(controls, "independent_audit_tolerance")?;
        let mut residuals = vec![
            (
                "maximum_material_residual",
                residual(report.audit.maximum_material_residual, "1", Some(tolerance)),
            ),
            (
                "maximum_simplex_residual",
                residual(report.audit.maximum_simplex_residual, "1", Some(tolerance)),
            ),
            (
                "maximum_tpd_recompute_residual",
                residual(
                    report.audit.maximum_tpd_recompute_residual,
                    "1",
                    Some(tolerance),
                ),
            ),
        ];
        for (key, value) in [
            (
                "maximum_log_fugacity_residual",
                report.audit.maximum_log_fugacity_residual,
            ),
            (
                "maximum_relative_fugacity_residual",
                report.audit.maximum_relative_fugacity_residual,
            ),
            (
                "rachford_rice_residual",
                report.audit.rachford_rice_residual,
            ),
        ] {
            if let Some(value) = value {
                residuals.push((key, residual(value, "1", Some(tolerance))));
            }
        }
        let conservation = object(&residuals);
        let payload = object(&[
            ("specification", self.canonical.clone()),
            ("parameter_source", quoted(&self.spec.parameter_source)),
            (
                "parameter_authority",
                quoted("caller declaration; not independently validated or admitted"),
            ),
            ("analysis", analysis),
        ]);
        let mut rows = vec![
            (
                "Model".into(),
                "Peng–Robinson pressure/temperature flash".into(),
            ),
            ("Temperature K".into(), number(self.spec.temperature_k)),
            ("Pressure Pa".into(), number(self.spec.pressure_pa)),
            (
                "Components".into(),
                self.spec
                    .components
                    .iter()
                    .map(|c| c.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
            (
                "Feed mole fractions".into(),
                array(
                    &self
                        .spec
                        .components
                        .iter()
                        .map(|c| number(c.mole_fraction))
                        .collect::<Vec<_>>(),
                ),
            ),
            (
                "Parameter source (caller declaration)".into(),
                self.spec.parameter_source.clone(),
            ),
        ];
        let status = required(&parsed, "phase_status")?
            .as_str()
            .ok_or_else(|| LabError::usage("phase kernel returned a missing phase status"))?;
        rows.push(("Phase status".into(), status.into()));
        let vapor_fraction = required(&parsed, "vapor_fraction_mol")?;
        rows.push((
            "Vapor molar fraction".into(),
            match vapor_fraction.as_f64() {
                Some(value) => number(value),
                None => "not defined for a homogeneous screened state".into(),
            },
        ));
        for key in ["homogeneous", "liquid", "vapor"] {
            let phase = required(&parsed, key)?;
            if phase != &JsonValue::Null {
                rows.push((
                    format!("{key} mole fractions"),
                    super::spec::canonical_json(required(phase, "mole_fractions")?),
                ));
            }
        }
        Ok(ResultRecord {
            payload,
            conservation,
            rows,
            svg: None,
        })
    }
}

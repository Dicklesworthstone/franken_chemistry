//! JSON contract adapter for caller-authored liquid solution models.

use super::{
    LabError,
    budget::Budget,
    engine::ResultRecord,
    output::{array, number, object, quoted, residual},
    spec::{check_keys, numeric, numeric_array, required, text_field},
};
use crate::{
    liquid_mix::{self, LiquidMixSpec, LiquidModel},
    mini_json::JsonValue,
};

pub struct PreparedMix {
    pub spec: LiquidMixSpec,
    pub parameter_source: String,
    pub canonical: String,
    pub phase_analysis: Option<super::liquid_phase_spec::PreparedPhase>,
}

fn failure(error: liquid_mix::LiquidMixError) -> LabError {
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

pub(super) fn parameter_source(value: &JsonValue) -> Result<String, LabError> {
    let source = text_field(value, "parameter_source")?;
    if source.trim().is_empty() || source.len() > 2048 || source.chars().any(char::is_control) {
        return Err(LabError::usage(
            "parameter_source must contain 1..=2048 printable UTF-8 bytes",
        ));
    }
    Ok(source.to_owned())
}

pub(super) fn range(value: &JsonValue, key: &str) -> Result<[f64; 2], LabError> {
    numeric_array(value, key, 2)?
        .try_into()
        .map_err(|_| LabError::usage(format!("{key} must contain exactly [minimum, maximum]")))
}

pub(super) fn matrix(
    value: &JsonValue,
    key: &str,
    count: usize,
) -> Result<Vec<Vec<f64>>, LabError> {
    let rows = required(value, key)?
        .as_arr()
        .ok_or_else(|| LabError::usage(format!("{key} must be a square nested array")))?;
    if rows.len() != count {
        return Err(LabError::usage(format!(
            "{key} must have {count} rows in declared component order"
        )));
    }
    rows.iter()
        .map(|row| {
            let values = row
                .as_arr()
                .ok_or_else(|| LabError::usage(format!("{key} rows must be arrays")))?;
            if values.len() != count {
                return Err(LabError::usage(format!(
                    "{key} must have {count} columns in declared component order"
                )));
            }
            values
                .iter()
                .map(|v| {
                    v.as_f64().filter(|n| n.is_finite()).ok_or_else(|| {
                        LabError::usage(format!("{key} must contain finite numbers"))
                    })
                })
                .collect()
        })
        .collect()
}

pub fn prepare(value: &JsonValue) -> Result<PreparedMix, LabError> {
    check_keys(
        value,
        &[
            "schema",
            "components",
            "temperature_k",
            "temperature_range_k",
            "model",
            "parameter_source",
            "phase_analysis",
        ],
    )?;
    if text_field(value, "schema")? != "r003.mix.v1" {
        return Err(LabError::usage("schema must be r003.mix.v1"));
    }
    let parameter_source = parameter_source(value)?;
    let components = required(value, "components")?
        .as_arr()
        .ok_or_else(|| LabError::usage("components must be an array"))?;
    if !(1..=liquid_mix::MAX_LIQUID_COMPONENTS).contains(&components.len()) {
        return Err(LabError::usage("components must contain 1..=16 entries"));
    }
    let mut species = Vec::with_capacity(components.len());
    let mut mole_fractions = Vec::with_capacity(components.len());
    for component in components {
        check_keys(component, &["id", "mole_fraction"])?;
        species.push(text_field(component, "id")?.to_owned());
        mole_fractions.push(numeric(component, "mole_fraction")?);
    }
    let count = components.len();
    let model = required(value, "model")?;
    let kind = text_field(model, "kind")?;
    let flat = |key| {
        matrix(model, key, count).map(|rows| rows.into_iter().flatten().collect::<Vec<f64>>())
    };
    let vector = |key| -> Result<Vec<f64>, LabError> {
        let values = numeric_array(model, key, count)?;
        if values.len() != count {
            return Err(LabError::usage(format!(
                "{key} must match the component count"
            )));
        }
        Ok(values)
    };
    let model = match kind {
        "nrtl" => {
            check_keys(model, &["kind", "a", "b_k", "alpha"])?;
            LiquidModel::Nrtl {
                a: flat("a")?,
                b_k: flat("b_k")?,
                alpha: flat("alpha")?,
            }
        }
        "uniquac" => {
            check_keys(model, &["kind", "a", "b_k", "r", "q", "q_prime"])?;
            LiquidModel::Uniquac {
                a: flat("a")?,
                b_k: flat("b_k")?,
                r: vector("r")?,
                q: vector("q")?,
                q_prime: model
                    .get("q_prime")
                    .map(|_| vector("q_prime"))
                    .transpose()?,
            }
        }
        "regular" => {
            check_keys(model, &["kind", "chi_constant", "chi_inverse_k"])?;
            LiquidModel::Regular {
                chi_constant: numeric(model, "chi_constant")?,
                chi_inverse_k: numeric(model, "chi_inverse_k")?,
            }
        }
        _ => {
            return Err(LabError::usage(
                "model.kind must be nrtl, uniquac or regular",
            ));
        }
    };
    let spec = LiquidMixSpec {
        species,
        mole_fractions,
        temperature_k: numeric(value, "temperature_k")?,
        temperature_range_k: range(value, "temperature_range_k")?,
        model,
    }
    .canonicalized()
    .map_err(failure)?;
    let phase_analysis = value
        .get("phase_analysis")
        .map(|input| super::liquid_phase_spec::prepare(input, &spec))
        .transpose()?;
    let mut canonical_fields = vec![
        ("schema", quoted("r003.mix.v1")),
        ("parameters", spec.canonical_json().map_err(failure)?),
        ("parameter_source", quoted(&parameter_source)),
        (
            "numerical_protocol",
            quoted("upstream-excess-gibbs-audits-and-binary-regular-coexistence-v1"),
        ),
    ];
    // Existing property-only requests retain their original scientific identity.
    // Requested phase calculations bind their model, search and resource controls.
    if let Some(phase) = &phase_analysis {
        canonical_fields.push(("phase_analysis", phase.canonical_json()?));
    }
    let canonical = object(&canonical_fields);
    Ok(PreparedMix {
        spec,
        parameter_source,
        canonical,
        phase_analysis,
    })
}

impl PreparedMix {
    pub fn run(&self, budget: &Budget) -> Result<ResultRecord, LabError> {
        budget.check()?;
        let report = liquid_mix::evaluate(&self.spec, || budget.cancelled()).map_err(failure)?;
        budget.check()?;
        let report_json = report.to_json();
        let parsed = crate::mini_json::parse_json(&report_json).map_err(|error| {
            LabError::new(
                "FCHEM-NUM-NONFINITE",
                error,
                "Resolve the nonrepresentable liquid diagnostic before interpreting it.",
                2,
            )
        })?;
        // The kernel owns every audit value and its applied tolerance. The
        // frozen outer envelope contains scalar residual records only.
        let audits = required(&parsed, "thermodynamic_audits")?;
        let phase = required(&parsed, "regular_solution_equilibrium")?;
        let tolerance = numeric(audits, "analytic_normalized_tolerance")?;
        let mut residuals = vec![(
            "euler_normalized_residual",
            residual(
                report.audits.euler_normalized_residual,
                "1",
                Some(tolerance),
            ),
        )];
        for (key, value) in [
            (
                "gibbs_duhem_max_normalized_residual",
                report.audits.gibbs_duhem_max_normalized_residual,
            ),
            (
                "gibbs_helmholtz_normalized_residual",
                report.audits.gibbs_helmholtz_normalized_residual,
            ),
        ] {
            if let Some(value) = value {
                residuals.push((key, residual(value, "1", Some(tolerance))));
            }
        }
        if let Some(equilibrium) = &report.equilibrium {
            residuals.push((
                "regular_material_balance_residual",
                residual(equilibrium.material_balance_residual, "1", Some(tolerance)),
            ));
            let phase_tolerance = numeric(phase, "chemical_equilibrium_tolerance_over_rt")?;
            for (key, value) in [
                (
                    "regular_chemical_potential_residual_over_rt",
                    equilibrium.chemical_potential_residual_over_rt,
                ),
                (
                    "regular_common_tangent_residual_over_rt",
                    equilibrium.common_tangent_residual_over_rt,
                ),
            ] {
                if let Some(value) = value {
                    residuals.push((key, residual(value, "1", Some(phase_tolerance))));
                }
            }
        }
        let phase_result = self
            .phase_analysis
            .as_ref()
            .map(|phase| phase.run(&self.spec, budget))
            .transpose()?;
        if let Some(phase) = &phase_result {
            residuals.extend(phase.residuals.iter().cloned());
        }
        let conservation = object(&residuals);
        let mut payload_fields = vec![
            ("specification", self.canonical.clone()),
            ("parameter_source", quoted(&self.parameter_source)),
            (
                "parameter_authority",
                quoted("caller declaration; not independently validated or admitted"),
            ),
            ("analysis", report_json),
        ];
        if let Some(phase) = &phase_result {
            payload_fields.push(("phase_analysis", phase.analysis.clone()));
        }
        let payload = object(&payload_fields);
        let mut rows = vec![
            ("Model".into(), format!("{} liquid solution", report.model)),
            ("Components".into(), self.spec.species.join(", ")),
            ("Temperature K".into(), number(self.spec.temperature_k)),
            (
                "Mole fractions".into(),
                array(
                    &self
                        .spec
                        .mole_fractions
                        .iter()
                        .copied()
                        .map(number)
                        .collect::<Vec<_>>(),
                ),
            ),
            (
                "Excess Gibbs energy J/mol".into(),
                number(report.properties.excess_gibbs_j_mol),
            ),
            (
                "Excess enthalpy J/mol".into(),
                number(report.properties.excess_enthalpy_j_mol),
            ),
            (
                "Parameter source (caller declaration)".into(),
                self.parameter_source.clone(),
            ),
        ];
        for (id, gamma) in report.species.iter().zip(&report.properties.gamma) {
            rows.push((format!("Activity coefficient {id}"), number(*gamma)));
        }
        if let Some(local) = &report.binary_local_stability {
            rows.push(("Local stability".into(), local.classification.into()));
            rows.push((
                "Thermodynamic factor".into(),
                number(local.thermodynamic_factor),
            ));
        }
        if let Some(equilibrium) = &report.equilibrium {
            rows.push(("Liquid phases".into(), equilibrium.phases.len().to_string()));
            for (i, phase) in equilibrium.phases.iter().enumerate() {
                rows.push((
                    format!("Phase {} molar fraction / composition", i + 1),
                    format!(
                        "{} / {}",
                        number(phase.fraction_of_total_moles),
                        array(&phase.mole_fractions.map(number))
                    ),
                ));
            }
        }
        if let Some(phase) = phase_result {
            rows.extend(phase.rows);
        } else {
            rows.push(("Scope".into(), match &self.spec.model {
                LiquidModel::Regular { .. } => "Binary regular-solution coexistence and local stability".into(),
                _ => "Homogeneous thermodynamics and binary local stability; phase_analysis was not requested".into(),
            }));
        }
        Ok(ResultRecord {
            payload,
            conservation,
            rows,
            svg: None,
        })
    }
}

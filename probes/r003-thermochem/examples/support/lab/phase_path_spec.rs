//! Isothermal pressure-path input and reporting around the shared PR flash owner.

use super::{
    LabError,
    budget::Budget,
    engine::ResultRecord,
    output::{number, object, quoted, residual},
    spec::{check_keys, numeric, required},
};
use crate::{
    mini_json::JsonValue,
    phase_flash::{FlashError, FlashSpec},
    phase_path::{self, PRESSURE_PATH_AUDIT_TOLERANCE, PressurePathControls, PressurePathSpec},
};

fn failure(error: FlashError) -> LabError {
    let exit = match error.code {
        "FCHEM-WK-BUDGET" | "FCHEM-WK-CANCELLED" => 3,
        "FCHEM-IO-SCHEMA-INVALID" | "FCHEM-IO-INVALID-SPEC" => 1,
        _ => 2,
    };
    LabError::new(error.code, error.what, error.fix, exit)
}

fn integer(
    value: &JsonValue,
    key: &str,
    minimum: usize,
    maximum: usize,
) -> Result<usize, LabError> {
    let count = numeric(value, key)?;
    if count < minimum as f64 || count > maximum as f64 || count.fract() != 0.0 {
        return Err(LabError::usage(format!(
            "{key} must be an integer in {minimum}..={maximum}"
        )));
    }
    Ok(count as usize)
}

pub fn prepare(value: &JsonValue, flash: &FlashSpec) -> Result<PressurePathSpec, LabError> {
    check_keys(value, &["pressures_pa", "controls"])?;
    let values = required(value, "pressures_pa")?
        .as_arr()
        .ok_or_else(|| LabError::usage("pressure_path.pressures_pa must be an ordered array"))?;
    if !(3..=128).contains(&values.len()) {
        return Err(LabError::usage(
            "pressure_path.pressures_pa requires 3..=128 pressures",
        ));
    }
    let pressures_pa = values
        .iter()
        .map(|value| {
            value.as_f64().filter(|p| p.is_finite()).ok_or_else(|| {
                LabError::usage("each pressure_path pressure must be a finite number in Pa")
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut controls = PressurePathControls::default();
    if let Some(input) = value.get("controls") {
        check_keys(
            input,
            &[
                "max_evaluations",
                "boundary_refinements",
                "max_wall_seconds",
            ],
        )?;
        if input.get("max_evaluations").is_some() {
            controls.max_evaluations = integer(input, "max_evaluations", 1, 512)?;
        }
        if input.get("boundary_refinements").is_some() {
            controls.boundary_refinements = integer(input, "boundary_refinements", 0, 32)?;
        }
        if input.get("max_wall_seconds").is_some() {
            controls.max_wall_seconds = numeric(input, "max_wall_seconds")?;
        }
    }
    PressurePathSpec {
        flash: flash.clone(),
        pressures_pa,
        controls,
    }
    .canonicalized()
    .map_err(failure)
}

pub fn run(
    spec: &PressurePathSpec,
    canonical: &str,
    budget: &Budget,
) -> Result<ResultRecord, LabError> {
    budget.check()?;
    let report = phase_path::evaluate(spec, || budget.cancelled()).map_err(failure)?;
    budget.check()?;
    let mut residuals = vec![
        (
            "maximum_material_residual",
            residual(
                report.audit.maximum_material_residual,
                "1",
                Some(PRESSURE_PATH_AUDIT_TOLERANCE),
            ),
        ),
        (
            "maximum_simplex_residual",
            residual(
                report.audit.maximum_simplex_residual,
                "1",
                Some(PRESSURE_PATH_AUDIT_TOLERANCE),
            ),
        ),
        (
            "maximum_tpd_recompute_residual",
            residual(
                report.audit.maximum_tpd_recompute_residual,
                "1",
                Some(PRESSURE_PATH_AUDIT_TOLERANCE),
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
            "maximum_rachford_rice_residual",
            report.audit.maximum_rachford_rice_residual,
        ),
    ] {
        if let Some(value) = value {
            residuals.push((
                key,
                residual(value, "1", Some(PRESSURE_PATH_AUDIT_TOLERANCE)),
            ));
        }
    }
    let payload = object(&[
        ("specification", canonical.to_owned()),
        ("parameter_source", quoted(&spec.flash.parameter_source)),
        (
            "parameter_authority",
            quoted("caller declaration; not independently validated or admitted"),
        ),
        ("analysis", report.to_json()),
    ]);
    let mut rows = vec![
        (
            "Model".into(),
            "Peng–Robinson isothermal pressure path".into(),
        ),
        ("Temperature K".into(), number(spec.flash.temperature_k)),
        (
            "Pressure order".into(),
            if spec.pressures_pa[0] > *spec.pressures_pa.last().unwrap() {
                "decreasing"
            } else {
                "increasing"
            }
            .into(),
        ),
        (
            "Requested states".into(),
            report.requested_points.to_string(),
        ),
        (
            "Resolved states including refinement".into(),
            report.resolved_points.to_string(),
        ),
        (
            "Unresolved states including refinement".into(),
            report.unresolved_points.to_string(),
        ),
        (
            "Phase-transition brackets".into(),
            report.transition_brackets.len().to_string(),
        ),
        (
            "Observed liquid-dropout turns".into(),
            report.dropout_witnesses.len().to_string(),
        ),
    ];
    for point in &report.points {
        if point.requested_index.is_none() {
            continue;
        }
        let summary = match &point.result {
            Ok(state) => match point.liquid_fraction_mol() {
                Some(fraction) => format!(
                    "{}; liquid fraction of total moles {}",
                    state.phase_status,
                    number(fraction)
                ),
                None => format!("{}; liquid/vapor fraction unassigned", state.phase_status),
            },
            Err(error) => format!("unresolved: {}: {}", error.code, error.what),
        };
        rows.push((
            format!("State at {} Pa", number(point.pressure_pa)),
            summary,
        ));
    }
    for (index, bracket) in report.transition_brackets.iter().enumerate() {
        rows.push((
            format!("Transition {}", index + 1),
            format!(
                "{} to {} Pa; {}",
                number(bracket.pressures_pa[0]),
                number(bracket.pressures_pa[1]),
                bracket.stop_reason
            ),
        ));
    }
    for (index, witness) in report.dropout_witnesses.iter().enumerate() {
        rows.push((
            format!("Dropout turn {} at descending pressures Pa", index + 1),
            format!(
                "{}, {}, {}",
                number(witness.pressures_pa[0]),
                number(witness.pressures_pa[1]),
                number(witness.pressures_pa[2])
            ),
        ));
        rows.push((
            format!("Dropout turn {} liquid fractions", index + 1),
            format!(
                "{}, {}, {}",
                number(witness.liquid_fractions[0]),
                number(witness.liquid_fractions[1]),
                number(witness.liquid_fractions[2])
            ),
        ));
    }
    rows.push(("Scope".into(), "Finite equilibrium pressure queries and transition brackets; unresolved states interrupt phase inference; no mixture critical locus or complete envelope certificate".into()));
    Ok(ResultRecord {
        payload,
        conservation: object(&residuals),
        rows,
        svg: None,
    })
}

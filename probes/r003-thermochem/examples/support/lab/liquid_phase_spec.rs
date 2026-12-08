//! Optional binary phase calculations sharing the liquid model's canonical axis.

use super::{
    LabError,
    budget::Budget,
    liquid_spec::range,
    output::{array, number, object, quoted, residual},
    spec::{check_keys, numeric, required, text_field},
};
use crate::{
    liquid_equilibrium::{self, LLE_AUDIT_TOLERANCE, LleControls},
    liquid_mix::{LiquidMixError, LiquidMixSpec, LiquidModel},
    liquid_vle::{self, AntoineVaporPressure, BinaryVleSpec, VLE_AUDIT_TOLERANCE},
    mini_json::JsonValue,
};

pub enum PreparedPhase {
    Lle(LleControls),
    Vle(BinaryVleSpec),
}

pub struct PhaseResult {
    pub analysis: String,
    pub residuals: Vec<(&'static str, String)>,
    pub rows: Vec<(String, String)>,
}

fn error_exit(code: &str) -> i32 {
    match code {
        "FCHEM-WK-BUDGET" | "FCHEM-WK-CANCELLED" => 3,
        "FCHEM-IO-INVALID-SPEC" | "FCHEM-IO-SCHEMA-INVALID" => 1,
        _ => 2,
    }
}

fn lle_failure(error: LiquidMixError) -> LabError {
    LabError::new(error.code, error.what, error.fix, error_exit(error.code))
}

fn vle_failure(error: liquid_vle::LiquidVleError) -> LabError {
    LabError::new(error.code, error.what, error.fix, error_exit(error.code))
}

fn count(value: &JsonValue, key: &str, maximum: usize) -> Result<usize, LabError> {
    let n = numeric(value, key)?;
    if n < 1.0 || n > maximum as f64 || n.fract() != 0.0 {
        return Err(LabError::usage(format!(
            "{key} must be an integer in 1..={maximum}"
        )));
    }
    Ok(n as usize)
}

pub fn prepare(value: &JsonValue, liquid: &LiquidMixSpec) -> Result<PreparedPhase, LabError> {
    if liquid.species.len() != 2 || matches!(liquid.model, LiquidModel::Regular { .. }) {
        return Err(LabError::physics(
            "phase_analysis requires a binary NRTL or UNIQUAC model; regular-solution coexistence is already included in its base report",
        ));
    }
    match text_field(value, "kind")? {
        "lle" => {
            check_keys(value, &["kind", "controls"])?;
            let mut controls = LleControls::default();
            if let Some(input) = value.get("controls") {
                check_keys(
                    input,
                    &[
                        "screen_intervals",
                        "max_root_iterations",
                        "max_evaluations",
                        "max_wall_seconds",
                    ],
                )?;
                if input.get("screen_intervals").is_some() {
                    controls.screen_intervals = count(input, "screen_intervals", 4096)?;
                }
                if input.get("max_root_iterations").is_some() {
                    controls.max_root_iterations = count(input, "max_root_iterations", 256)?;
                }
                if input.get("max_evaluations").is_some() {
                    controls.max_evaluations = count(input, "max_evaluations", 1_000_000)?;
                }
                if input.get("max_wall_seconds").is_some() {
                    controls.max_wall_seconds = numeric(input, "max_wall_seconds")?;
                }
            }
            controls.validate().map_err(lle_failure)?;
            Ok(PreparedPhase::Lle(controls))
        }
        "vle" => {
            check_keys(
                value,
                &["kind", "vapor_pressures", "pressure_range_pa", "samples"],
            )?;
            let laws = required(value, "vapor_pressures")?
                .as_arr()
                .ok_or_else(|| {
                    LabError::usage(
                        "vapor_pressures must be an array with one species-bound law per component",
                    )
                })?;
            if laws.len() != 2 {
                return Err(LabError::usage(
                    "vapor_pressures must contain exactly two species-bound laws",
                ));
            }
            let vapor_pressures = laws
                .iter()
                .map(|law| {
                    check_keys(
                        law,
                        &[
                            "species",
                            "source",
                            "a",
                            "b_k",
                            "c_k",
                            "temperature_range_k",
                        ],
                    )?;
                    Ok(AntoineVaporPressure {
                        species: text_field(law, "species")?.to_owned(),
                        source: text_field(law, "source")?.to_owned(),
                        a: numeric(law, "a")?,
                        b_k: numeric(law, "b_k")?,
                        c_k: numeric(law, "c_k")?,
                        temperature_range_k: range(law, "temperature_range_k")?,
                    })
                })
                .collect::<Result<Vec<_>, LabError>>()?;
            let spec = BinaryVleSpec {
                liquid: liquid.clone(),
                vapor_pressures,
                pressure_range_pa: range(value, "pressure_range_pa")?,
                samples: count(value, "samples", 1001)?,
            }
            .canonicalized()
            .map_err(vle_failure)?;
            Ok(PreparedPhase::Vle(spec))
        }
        _ => Err(LabError::usage("phase_analysis.kind must be lle or vle")),
    }
}

impl PreparedPhase {
    pub fn canonical_json(&self) -> Result<String, LabError> {
        match self {
            Self::Lle(controls) => Ok(object(&[
                ("kind", quoted("lle")),
                ("controls", controls.canonical_json()),
            ])),
            Self::Vle(spec) => Ok(object(&[
                ("kind", quoted("vle")),
                ("specification", spec.canonical_json().map_err(vle_failure)?),
            ])),
        }
    }

    pub fn run(&self, liquid: &LiquidMixSpec, budget: &Budget) -> Result<PhaseResult, LabError> {
        budget.check()?;
        let result = match self {
            Self::Lle(controls) => {
                let report = liquid_equilibrium::evaluate(liquid, controls, || budget.cancelled())
                    .map_err(lle_failure)?;
                let mut residuals = vec![(
                    "lle_material_balance_residual",
                    residual(
                        report.material_balance_residual,
                        "1",
                        Some(LLE_AUDIT_TOLERANCE),
                    ),
                )];
                for (name, value) in [
                    (
                        "lle_chemical_potential_residual_over_rt",
                        report.chemical_potential_residual_over_rt,
                    ),
                    (
                        "lle_common_tangent_residual_over_rt",
                        report.common_tangent_residual_over_rt,
                    ),
                ] {
                    if let Some(value) = value {
                        residuals.push((name, residual(value, "1", Some(LLE_AUDIT_TOLERANCE))));
                    }
                }
                let mut rows = vec![
                    (
                        "Phase analysis".into(),
                        "Binary liquid–liquid coexistence".into(),
                    ),
                    (
                        "Feed classification".into(),
                        report.feed_classification.into(),
                    ),
                    ("Liquid phases".into(), report.phases.len().to_string()),
                    (
                        "Gibbs change / RT".into(),
                        number(report.gibbs_change_over_rt),
                    ),
                    (
                        "Discovered tie lines".into(),
                        report.tie_lines.len().to_string(),
                    ),
                    (
                        "Spinodal x of first canonical component".into(),
                        array(
                            &report
                                .spinodal_points
                                .iter()
                                .copied()
                                .map(number)
                                .collect::<Vec<_>>(),
                        ),
                    ),
                ];
                for (index, phase) in report.phases.iter().enumerate() {
                    rows.push((
                        format!("Phase {} fraction / mole fractions", index + 1),
                        format!(
                            "{} / {}",
                            number(phase.fraction_of_total_moles),
                            array(&phase.mole_fractions.map(number))
                        ),
                    ));
                }
                rows.push(("Phase scope".into(), "Common-tangent and material audits with a finite support screen; no global-minimum certificate".into()));
                PhaseResult {
                    analysis: report.to_json(),
                    residuals,
                    rows,
                }
            }
            Self::Vle(spec) => {
                let report =
                    liquid_vle::evaluate(spec, || budget.cancelled()).map_err(vle_failure)?;
                let mut residuals = vec![
                    (
                        "vle_maximum_log_fugacity_residual",
                        residual(
                            report.maximum_log_fugacity_residual,
                            "1",
                            Some(VLE_AUDIT_TOLERANCE),
                        ),
                    ),
                    (
                        "vle_maximum_bubble_sum_residual",
                        residual(
                            report.maximum_bubble_sum_residual,
                            "1",
                            Some(VLE_AUDIT_TOLERANCE),
                        ),
                    ),
                    (
                        "vle_maximum_vapor_simplex_residual",
                        residual(
                            report.maximum_vapor_simplex_residual,
                            "1",
                            Some(VLE_AUDIT_TOLERANCE),
                        ),
                    ),
                ];
                if !report.azeotropes.is_empty() {
                    residuals.push((
                        "vle_maximum_azeotrope_composition_residual",
                        residual(
                            report.maximum_azeotrope_composition_residual,
                            "1",
                            Some(VLE_AUDIT_TOLERANCE),
                        ),
                    ));
                }
                let mut rows = vec![
                    ("Phase analysis".into(), "Isothermal modified-Raoult bubble/dew curve".into()),
                    ("Declared curve samples".into(), report.points.len().to_string()),
                    ("Screened homogeneous azeotropes".into(), report.azeotropes.len().to_string()),
                    ("Excluded azeotropic candidates".into(), report.excluded_azeotropes.len().to_string()),
                    ("Pure saturation pressures Pa".into(), array(&report.saturation_pressures_pa.map(number))),
                    ("Phase scope".into(), "Ideal vapor; caller Antoine laws; finite liquid-stability and root screening; excluded liquid branches remain explicit".into()),
                ];
                for (index, root) in report.azeotropes.iter().enumerate() {
                    rows.push((
                        format!("Azeotrope {} liquid / vapor mole fractions", index + 1),
                        format!(
                            "{} / {}",
                            array(&root.equilibrium.liquid_mole_fractions.map(number)),
                            array(&root.equilibrium.vapor_mole_fractions.map(number))
                        ),
                    ));
                    rows.push((
                        format!("Azeotrope {} pressure Pa", index + 1),
                        number(root.equilibrium.pressure_pa),
                    ));
                }
                PhaseResult {
                    analysis: report.to_json(),
                    residuals,
                    rows,
                }
            }
        };
        budget.check()?;
        Ok(result)
    }
}

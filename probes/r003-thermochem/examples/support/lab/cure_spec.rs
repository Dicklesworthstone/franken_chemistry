//! Bounded JSON adapter for caller-declared lumped cure models.
use super::{
    LabError,
    budget::Budget,
    engine::ResultRecord,
    liquid_spec::{parameter_source, range},
    output::{number, object, quoted, residual},
    spec::{check_keys, numeric, numeric_array, required, text_field},
};
use crate::{
    condensed_runner::{FRANKENSCIPY_REV, IntegrationControls, IntegrationError, StiffMethod},
    cure::{self, Arrhenius, CureKinetics, CureSpec, CureThermal, DiBenedetto, DiffusionPolicy},
    mini_json::JsonValue,
};

pub struct PreparedCure {
    pub spec: CureSpec,
    pub controls: IntegrationControls,
    pub canonical: String,
}

pub(super) fn integration_failure(error: IntegrationError) -> LabError {
    let exit = match error.code {
        "FCHEM-WK-BUDGET" | "FCHEM-WK-CANCELLED" => 3,
        "FCHEM-IO-INVALID-SPEC" => 1,
        _ => 2,
    };
    LabError::new(error.code, error.what, error.fix, exit)
}

fn failure(error: cure::CureError) -> LabError {
    integration_failure(IntegrationError {
        code: error.code,
        what: error.what,
        fix: error.fix,
    })
}

pub(super) fn integer(value: &JsonValue, key: &str, maximum: usize) -> Result<usize, LabError> {
    let number = numeric(value, key)?;
    if number < 1.0 || number > maximum as f64 || number.fract() != 0.0 {
        return Err(LabError::usage(format!(
            "{key} must be an integer in 1..={maximum}"
        )));
    }
    Ok(number as usize)
}

pub(super) fn method(value: &str) -> Result<StiffMethod, LabError> {
    match value {
        "bdf" => Ok(StiffMethod::Bdf),
        "radau" => Ok(StiffMethod::Radau),
        _ => Err(LabError::usage("solver method must be bdf or radau")),
    }
}

fn arrhenius(value: &JsonValue) -> Result<Arrhenius, LabError> {
    check_keys(
        value,
        &["pre_exponential_per_s", "activation_energy_j_per_mol"],
    )?;
    Ok(Arrhenius {
        pre_exponential_per_s: numeric(value, "pre_exponential_per_s")?,
        activation_energy_j_per_mol: numeric(value, "activation_energy_j_per_mol")?,
    })
}

pub fn prepare(value: &JsonValue) -> Result<PreparedCure, LabError> {
    check_keys(
        value,
        &[
            "schema",
            "parameter_source",
            "temperature_range_k",
            "initial_conversion",
            "initial_temperature_k",
            "gel_conversion",
            "kinetics",
            "thermal",
            "glass_transition",
            "diffusion",
            "solver",
        ],
    )?;
    if text_field(value, "schema")? != "r003.cure.v1" {
        return Err(LabError::usage("schema must be r003.cure.v1"));
    }
    let kinetics = required(value, "kinetics")?;
    check_keys(kinetics, &["primary", "autocatalytic", "m", "n"])?;
    let thermal = required(value, "thermal")?;
    check_keys(
        thermal,
        &[
            "density_kg_per_m3",
            "heat_capacity_j_per_kg_k",
            "reaction_enthalpy_j_per_kg",
            "heat_transfer_w_per_m3_k",
            "mold_temperature_k",
        ],
    )?;
    let glass = required(value, "glass_transition")?;
    check_keys(glass, &["uncured_tg_k", "fully_cured_tg_k", "lambda"])?;
    let diffusion = required(value, "diffusion")?;
    let diffusion = match text_field(diffusion, "kind")? {
        "disabled" => {
            check_keys(diffusion, &["kind"])?;
            DiffusionPolicy::Disabled
        }
        "rabinowitch-exponential-mobility" => {
            check_keys(
                diffusion,
                &["kind", "rate_at_tg_per_s", "transition_width_k"],
            )?;
            DiffusionPolicy::Rabinowitch {
                rate_at_tg_per_s: numeric(diffusion, "rate_at_tg_per_s")?,
                transition_width_k: numeric(diffusion, "transition_width_k")?,
            }
        }
        _ => {
            return Err(LabError::usage(
                "diffusion.kind must be disabled or rabinowitch-exponential-mobility",
            ));
        }
    };
    let spec = CureSpec {
        source: parameter_source(value)?,
        temperature_range_k: range(value, "temperature_range_k")?,
        initial_conversion: numeric(value, "initial_conversion")?,
        initial_temperature_k: numeric(value, "initial_temperature_k")?,
        gel_conversion: numeric(value, "gel_conversion")?,
        kinetics: CureKinetics {
            primary: arrhenius(required(kinetics, "primary")?)?,
            autocatalytic: arrhenius(required(kinetics, "autocatalytic")?)?,
            m: numeric(kinetics, "m")?,
            n: numeric(kinetics, "n")?,
        },
        thermal: CureThermal {
            density_kg_per_m3: numeric(thermal, "density_kg_per_m3")?,
            heat_capacity_j_per_kg_k: numeric(thermal, "heat_capacity_j_per_kg_k")?,
            reaction_enthalpy_j_per_kg: numeric(thermal, "reaction_enthalpy_j_per_kg")?,
            heat_transfer_w_per_m3_k: numeric(thermal, "heat_transfer_w_per_m3_k")?,
            mold_temperature_k: numeric(thermal, "mold_temperature_k")?,
        },
        glass_transition: DiBenedetto {
            uncured_tg_k: numeric(glass, "uncured_tg_k")?,
            fully_cured_tg_k: numeric(glass, "fully_cured_tg_k")?,
            lambda: numeric(glass, "lambda")?,
        },
        diffusion,
    };
    spec.validate().map_err(failure)?;
    let solver = required(value, "solver")?;
    check_keys(
        solver,
        &[
            "method",
            "end_time_s",
            "samples",
            "rtol",
            "atol",
            "max_step_s",
            "max_accepted_steps",
            "max_rhs_evaluations",
            "max_wall_seconds",
        ],
    )?;
    let controls = IntegrationControls {
        method: method(text_field(solver, "method")?)?,
        end_time: numeric(solver, "end_time_s")?,
        samples: integer(solver, "samples", 5001)?,
        rtol: numeric(solver, "rtol")?,
        atol: numeric_array(solver, "atol", 2)?,
        max_step: numeric(solver, "max_step_s")?,
        max_accepted_steps: integer(solver, "max_accepted_steps", 1_000_000)?,
        max_rhs_evaluations: integer(solver, "max_rhs_evaluations", 5_000_000)?,
        max_wall_seconds: numeric(solver, "max_wall_seconds")?,
    };
    controls.validate(2).map_err(integration_failure)?;
    let canonical = object(&[
        ("schema", quoted("r003.cure.v1")),
        ("parameters", spec.canonical_json().map_err(failure)?),
        ("solver", controls.canonical_json()),
        ("frankenscipy_rev", quoted(FRANKENSCIPY_REV)),
        ("time_unit", quoted("s")),
        (
            "energy_audit_subdivisions",
            cure::CURE_ENERGY_AUDIT_SUBDIVISIONS.to_string(),
        ),
        (
            "numerical_protocol",
            quoted("single-stiff-trajectory-with-dense-gel-and-thermal-events-v1"),
        ),
    ]);
    Ok(PreparedCure {
        spec,
        controls,
        canonical,
    })
}

impl PreparedCure {
    pub fn run(&self, budget: &Budget) -> Result<ResultRecord, LabError> {
        budget.check()?;
        let report = cure::evaluate(&self.spec, &self.controls, &mut || budget.cancelled())
            .map_err(failure)?;
        budget.check()?;
        let energy = &report.energy;
        let conservation = object(&[
            (
                "independent_energy_residual",
                residual(energy.independent_residual_j_per_m3, "J/m^3", None),
            ),
            (
                "relative_independent_energy_residual",
                residual(energy.relative_independent_residual, "1", None),
            ),
            (
                "heat_loss_quadrature_refinement_difference",
                residual(
                    energy.quadrature_refinement_difference_j_per_m3,
                    "J/m^3",
                    None,
                ),
            ),
            (
                "coordinate_energy_closure",
                residual(energy.coordinate_closure_residual_j_per_m3, "J/m^3", None),
            ),
        ]);
        let final_sample = report.samples.last().ok_or_else(|| {
            LabError::new(
                "FCHEM-NUM-SOLVER-FAILURE",
                "cure solver returned no samples",
                "Resolve the missing trajectory before interpreting the cure model.",
                2,
            )
        })?;
        let rows = vec![
            (
                "Model".into(),
                "Lumped Kamal–Sourour / DiBenedetto cure".into(),
            ),
            ("Solver".into(), self.controls.method.name().into()),
            ("Final conversion".into(), number(final_sample.conversion)),
            (
                "Final temperature K".into(),
                number(final_sample.temperature_k),
            ),
            (
                "Peak temperature K / time s".into(),
                format!(
                    "{} / {}",
                    number(report.peak.temperature_k),
                    number(report.peak.time_s)
                ),
            ),
            ("Peak resolution".into(), report.peak.location.into()),
            (
                "Gel time s".into(),
                report.gel_event.as_ref().map_or_else(
                    || {
                        if report.gel_initially_reached {
                            "initially reached".into()
                        } else {
                            "not reached within horizon".into()
                        }
                    },
                    |event| number(event.time_s),
                ),
            ),
            (
                "Remaining reaction energy J/m³".into(),
                number(energy.final_remaining_reaction_energy_j_per_m3),
            ),
            (
                "Heat transferred to mold J/m³".into(),
                number(energy.integrated_heat_to_mold_j_per_m3),
            ),
            (
                "Independent energy residual J/m³".into(),
                number(energy.independent_residual_j_per_m3),
            ),
            (
                "Parameter source (caller declaration)".into(),
                self.spec.source.clone(),
            ),
        ];
        Ok(ResultRecord {
            payload: object(&[
                ("specification", self.canonical.clone()),
                (
                    "parameter_authority",
                    quoted("caller declaration; not independently validated or admitted"),
                ),
                ("analysis", report.to_json()),
            ]),
            conservation,
            rows,
            svg: None,
        })
    }
}

//! Dimensionless Oregonator command and independent stiff-solver comparison.
use super::{
    LabError,
    budget::Budget,
    cure_spec::{integer, integration_failure, method},
    engine::ResultRecord,
    output::{array, number, object, quoted},
    spec::{check_keys, numeric, numeric_array, text_field},
};
use crate::{
    condensed_runner::{FRANKENSCIPY_REV, StiffMethod},
    mini_json::JsonValue,
    oregonator::{self, OregonatorReport, OregonatorSpec},
};

pub struct PreparedBz {
    pub spec: OregonatorSpec,
    pub method: Option<StiffMethod>,
    pub canonical: String,
}

/// The convenient --f spelling becomes the same explicit input as --spec.
/// Defaults come from the numerical model, so there is one source of truth.
pub fn default_spec(f: f64) -> String {
    let spec = OregonatorSpec::default_for_f(f);
    object(&[
        ("schema", quoted("r003.bz.v1")),
        ("method", quoted("bdf")),
        ("f", number(spec.f)),
        ("epsilon", number(spec.epsilon)),
        ("epsilon_prime", number(spec.epsilon_prime)),
        ("q", number(spec.q)),
        ("end_tau", number(spec.end_tau)),
        ("samples", spec.samples.to_string()),
        ("rtol", number(spec.rtol)),
        ("atol", number(spec.atol)),
        ("max_step_tau", number(spec.max_step_tau)),
        ("initial", "null".into()),
    ])
}

pub fn prepare(value: &JsonValue) -> Result<PreparedBz, LabError> {
    check_keys(
        value,
        &[
            "schema",
            "method",
            "f",
            "epsilon",
            "epsilon_prime",
            "q",
            "end_tau",
            "samples",
            "rtol",
            "atol",
            "max_step_tau",
            "initial",
        ],
    )?;
    if text_field(value, "schema")? != "r003.bz.v1" {
        return Err(LabError::usage("schema must be r003.bz.v1"));
    }
    let method_name = text_field(value, "method")?;
    let selected_method = match method_name {
        "compare" => None,
        _ => Some(method(method_name)?),
    };
    let initial = match value.get("initial") {
        None | Some(JsonValue::Null) => None,
        _ => Some(
            numeric_array(value, "initial", 3)?
                .try_into()
                .map_err(|_| LabError::usage("initial must be null or exactly [x, y, z]"))?,
        ),
    };
    let spec = OregonatorSpec {
        f: numeric(value, "f")?,
        epsilon: numeric(value, "epsilon")?,
        epsilon_prime: numeric(value, "epsilon_prime")?,
        q: numeric(value, "q")?,
        end_tau: numeric(value, "end_tau")?,
        samples: integer(value, "samples", 20_001)?,
        rtol: numeric(value, "rtol")?,
        atol: numeric(value, "atol")?,
        max_step_tau: numeric(value, "max_step_tau")?,
        initial,
    };
    spec.validate().map_err(integration_failure)?;
    let canonical = object(&[
        ("schema", quoted("r003.bz.v1")),
        ("method", quoted(method_name)),
        ("parameters", spec.canonical_json()),
        ("frankenscipy_rev", quoted(FRANKENSCIPY_REV)),
        ("time_unit", quoted("dimensionless tau")),
        (
            "comparison_protocol",
            quoted(
                "independent BDF and Radau; cumulative work cap; period agreement at most 0.5 percent; no bifurcation proof",
            ),
        ),
    ]);
    Ok(PreparedBz {
        spec,
        method: selected_method,
        canonical,
    })
}

fn summary(report: &OregonatorReport) -> Vec<(String, String)> {
    vec![
        (
            "Model".into(),
            "Dimensionless three-variable Oregonator".into(),
        ),
        ("Solver".into(), report.method.name().into()),
        ("f".into(), number(report.spec.f)),
        (
            "Observation horizon tau".into(),
            number(report.spec.end_tau),
        ),
        ("Observed regime".into(), report.diagnostics.regime.into()),
        (
            "Stable cycles observed".into(),
            report.diagnostics.stable_cycle_count.to_string(),
        ),
        (
            "Period tau".into(),
            report
                .diagnostics
                .period_tau
                .map_or_else(|| "unresolved or inapplicable".into(), number),
        ),
        (
            "Positive fixed point [x,y,z]".into(),
            array(&report.steady_state.map(number)),
        ),
        (
            "Fixed-point linear stability".into(),
            if report.linear_stability.stable {
                "stable"
            } else {
                "not linearly stable"
            }
            .into(),
        ),
        (
            "Scope".into(),
            "Finite trajectory and local stability; dimensionless uncalibrated model".into(),
        ),
    ]
}

impl PreparedBz {
    pub fn run(&self, budget: &Budget) -> Result<ResultRecord, LabError> {
        budget.check()?;
        let (analysis, rows) = if let Some(method) = self.method {
            let report = oregonator::run(&self.spec, method, || budget.cancelled())
                .map_err(integration_failure)?;
            (report.to_json(), summary(&report))
        } else {
            let report = oregonator::compare(&self.spec, || budget.cancelled())
                .map_err(integration_failure)?;
            let mut rows = summary(&report.bdf);
            rows.push((
                "Independent comparison".into(),
                "BDF / Radau numerical consistency".into(),
            ));
            rows.push((
                "Relative period difference".into(),
                report
                    .relative_period_difference
                    .map_or_else(|| "inapplicable to steady trajectories".into(), number),
            ));
            rows.push((
                "Normalized endpoint difference".into(),
                number(report.normalized_endpoint_difference),
            ));
            (report.to_json(), rows)
        };
        budget.check()?;
        Ok(ResultRecord {
            payload: object(&[
                ("specification", self.canonical.clone()),
                (
                    "parameter_authority",
                    quoted(
                        "FW-52.07 nondimensional model; caller-declared parameters; no empirical calibration",
                    ),
                ),
                (
                    "conservation_scope",
                    quoted(
                        "Open reduced model; x, y, z are scaled variables with no declared closed elemental or energy inventory",
                    ),
                ),
                ("analysis", analysis),
            ]),
            conservation: "{}".into(),
            rows,
            svg: None,
        })
    }
}

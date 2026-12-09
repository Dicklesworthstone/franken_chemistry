//! Bounded isothermal pressure paths composed from the unchanged PR flash owner.
//!
//! A path retains failed physical states explicitly, refines only witnessed
//! changes of sampled phase count, and finds finite liquid-dropout turns within
//! contiguous resolved two-phase samples. It proves neither a complete phase
//! envelope nor the location of a mixture critical point or cricondentherm.
#![forbid(unsafe_code)]

use std::time::Instant;

use fs_math::det::{exp, ln};

use crate::mini_json::json_escape;
use crate::phase_flash::{self, FlashError, FlashReport, FlashSpec};

pub const PRESSURE_PATH_AUDIT_TOLERANCE: f64 = 1e-10;
pub const MAX_REQUESTED_PRESSURES: usize = 128;
pub const RELATIVE_PRESSURE_TOLERANCE: f64 = 1e-5;
pub const MINIMUM_DROPOUT_CHANGE: f64 = 1e-8;
const BUDGET: &str = "FCHEM-WK-BUDGET";
const SCHEMA: &str = "FCHEM-IO-SCHEMA-INVALID";
const DOMAIN: &str = "FCHEM-CLM-OUT-OF-REGIME";

fn error(code: &'static str, what: impl Into<String>) -> FlashError {
    FlashError {
        code,
        what: what.into(),
        fix: match code {
            BUDGET => {
                "Reduce the pressure path or its refinement work within the shared run allowance."
            }
            SCHEMA => {
                "Supply a bounded strictly monotone pressure list starting at pressure_pa and finite supported controls."
            }
            _ => {
                "Review the declared model and domains, inspect unresolved state refusals, and obtain independent phase measurements before treating model calculations as material evidence."
            }
        },
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PressurePathControls {
    pub max_evaluations: usize,
    pub boundary_refinements: usize,
    pub max_wall_seconds: f64,
}
impl Default for PressurePathControls {
    fn default() -> Self {
        Self {
            max_evaluations: 256,
            boundary_refinements: 8,
            max_wall_seconds: 15.0,
        }
    }
}
impl PressurePathControls {
    pub fn validate(&self) -> Result<(), FlashError> {
        if !(1..=512).contains(&self.max_evaluations)
            || self.boundary_refinements > 32
            || !self.max_wall_seconds.is_finite()
            || self.max_wall_seconds <= 0.0
            || self.max_wall_seconds > 15.0
        {
            return Err(error(
                SCHEMA,
                "Pressure-path controls require 1..512 state evaluations, 0..32 boundary refinements, and 0 < wall seconds <= 15.",
            ));
        }
        Ok(())
    }
    pub fn canonical_json(&self) -> String {
        object(&[
            (
                "protocol",
                quoted("independent-pr-state-path-and-finite-dropout-witness-v1"),
            ),
            ("max_evaluations", self.max_evaluations.to_string()),
            (
                "boundary_refinements",
                self.boundary_refinements.to_string(),
            ),
            ("max_wall_seconds", number(self.max_wall_seconds)),
            (
                "maximum_requested_pressures",
                MAX_REQUESTED_PRESSURES.to_string(),
            ),
            (
                "relative_pressure_tolerance",
                number(RELATIVE_PRESSURE_TOLERANCE),
            ),
            ("minimum_dropout_change", number(MINIMUM_DROPOUT_CHANGE)),
            (
                "independent_audit_tolerance",
                number(PRESSURE_PATH_AUDIT_TOLERANCE),
            ),
            (
                "midpoint_policy",
                quoted("geometric midpoint; independent fresh PT solve"),
            ),
            (
                "unresolved_policy",
                quoted(
                    "retain physical or numerical state refusals; abort the entire request on resource exhaustion",
                ),
            ),
        ])
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PressurePathSpec {
    pub flash: FlashSpec,
    pub pressures_pa: Vec<f64>,
    pub controls: PressurePathControls,
}
impl PressurePathSpec {
    pub fn canonicalized(&self) -> Result<Self, FlashError> {
        let flash = self.flash.canonicalized()?;
        self.controls.validate()?;
        if !(3..=MAX_REQUESTED_PRESSURES).contains(&self.pressures_pa.len()) {
            return Err(error(
                SCHEMA,
                "An isothermal path requires 3..128 requested pressures.",
            ));
        }
        if self.pressures_pa.iter().any(|p| {
            !p.is_finite()
                || *p <= 0.0
                || *p < flash.pressure_range_pa[0]
                || *p > flash.pressure_range_pa[1]
        }) {
            return Err(error(
                DOMAIN,
                "Every requested pressure must lie inside the declared positive finite pressure support.",
            ));
        }
        let increasing = self.pressures_pa.windows(2).all(|w| w[1] > w[0]);
        let decreasing = self.pressures_pa.windows(2).all(|w| w[1] < w[0]);
        if !increasing && !decreasing {
            return Err(error(
                SCHEMA,
                "Requested pressures must be strictly monotone, without duplicates or direction changes.",
            ));
        }
        if self.pressures_pa[0] != flash.pressure_pa {
            return Err(error(
                SCHEMA,
                "pressure_pa must equal the first requested pressure; no unused reference state is permitted.",
            ));
        }
        Ok(Self {
            flash,
            pressures_pa: self.pressures_pa.clone(),
            controls: self.controls.clone(),
        })
    }
    pub fn canonical_json(&self) -> Result<String, FlashError> {
        let spec = self.canonicalized()?;
        Ok(object(&[
            ("schema", quoted("r003.flash-pressure-path.v1")),
            ("flash", spec.flash.canonical_json()?),
            ("pressures_pa", numbers(&spec.pressures_pa)),
            ("direction", quoted(direction(&spec))),
            ("controls", spec.controls.canonical_json()),
        ]))
    }
}
fn direction(spec: &PressurePathSpec) -> &'static str {
    if spec.pressures_pa[0] > spec.pressures_pa[1] {
        "decreasing_pressure"
    } else {
        "increasing_pressure"
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PressurePathPoint {
    pub pressure_pa: f64,
    pub requested_index: Option<usize>,
    pub refinement_of_requested_interval: Option<usize>,
    pub result: Result<FlashReport, FlashError>,
}
impl PressurePathPoint {
    pub fn liquid_fraction_mol(&self) -> Option<f64> {
        self.result
            .as_ref()
            .ok()
            .and_then(|r| r.vapor_fraction_mol.map(|beta| 1.0 - beta))
    }
    pub fn phase_count(&self) -> Option<usize> {
        self.result.as_ref().ok().map(|r| r.phase_count)
    }
    pub fn status(&self) -> &'static str {
        self.result
            .as_ref()
            .map_or("unresolved", |r| r.phase_status)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PressureTransitionBracket {
    pub requested_interval: usize,
    pub pressures_pa: [f64; 2],
    pub phase_counts: [usize; 2],
    pub relative_pressure_width: f64,
    pub refinement_evaluations: usize,
    pub stop_reason: &'static str,
    pub unresolved_pressure_pa: Option<f64>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct LiquidDropoutWitness {
    pub point_indices: [usize; 3],
    pub pressures_pa: [f64; 3],
    pub liquid_fractions: [f64; 3],
    pub rise: f64,
    pub fall: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PressurePathAudit {
    pub maximum_material_residual: f64,
    pub maximum_simplex_residual: f64,
    pub maximum_tpd_recompute_residual: f64,
    pub maximum_log_fugacity_residual: Option<f64>,
    pub maximum_relative_fugacity_residual: Option<f64>,
    pub maximum_rachford_rice_residual: Option<f64>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PressurePathReport {
    pub spec: PressurePathSpec,
    pub points: Vec<PressurePathPoint>,
    pub transition_brackets: Vec<PressureTransitionBracket>,
    pub dropout_witnesses: Vec<LiquidDropoutWitness>,
    pub audit: PressurePathAudit,
    pub evaluations: usize,
    pub requested_points: usize,
    pub resolved_points: usize,
    pub unresolved_points: usize,
}

struct Work<'a, C> {
    spec: &'a PressurePathSpec,
    cancelled: C,
    started: Instant,
    evaluations: usize,
}
impl<C: FnMut() -> bool> Work<'_, C> {
    fn stopped(&mut self) -> bool {
        (self.cancelled)()
            || self.started.elapsed().as_secs_f64() >= self.spec.controls.max_wall_seconds
    }
    fn check(&mut self) -> Result<(), FlashError> {
        if self.stopped() {
            Err(error(
                BUDGET,
                "Pressure path cancelled or its shared wall-time cap was reached.",
            ))
        } else {
            Ok(())
        }
    }
    fn at(
        &mut self,
        pressure_pa: f64,
        requested_index: Option<usize>,
        interval: Option<usize>,
    ) -> Result<PressurePathPoint, FlashError> {
        self.check()?;
        if self.evaluations >= self.spec.controls.max_evaluations {
            return Err(error(
                BUDGET,
                "Pressure path exhausted its total PT-evaluation allowance.",
            ));
        }
        self.evaluations += 1;
        let mut flash = self.spec.flash.clone();
        flash.pressure_pa = pressure_pa;
        let result = phase_flash::evaluate(&flash, || self.stopped());
        self.check()?;
        if let Err(ref refusal) = result {
            if refusal.code == BUDGET || refusal.code == "FCHEM-WK-CANCELLED" {
                return Err(refusal.clone());
            }
        }
        Ok(PressurePathPoint {
            pressure_pa,
            requested_index,
            refinement_of_requested_interval: interval,
            result,
        })
    }
}
fn relative_width(a: f64, b: f64) -> f64 {
    1.0 - a.min(b) / a.max(b)
}

fn refine<C: FnMut() -> bool>(
    work: &mut Work<C>,
    points: &mut Vec<PressurePathPoint>,
    interval: usize,
) -> Result<Option<PressureTransitionBracket>, FlashError> {
    let (mut a, mut b) = (interval, interval + 1);
    let Some((na, nb)) = points[a].phase_count().zip(points[b].phase_count()) else {
        return Ok(None);
    };
    if na == nb {
        return Ok(None);
    }
    let mut evaluations = 0;
    let mut stop_reason = "refinement_limit";
    let mut unresolved_pressure = None;
    for _ in 0..work.spec.controls.boundary_refinements {
        work.check()?;
        let (pa, pb) = (points[a].pressure_pa, points[b].pressure_pa);
        if relative_width(pa, pb) <= RELATIVE_PRESSURE_TOLERANCE {
            stop_reason = "pressure_tolerance";
            break;
        }
        let midpoint = exp(0.5 * ln(pa) + 0.5 * ln(pb));
        if !midpoint.is_finite() || midpoint <= pa.min(pb) || midpoint >= pa.max(pb) {
            stop_reason = "floating_point_resolution";
            break;
        }
        let point = work.at(midpoint, None, Some(interval))?;
        let count = point.phase_count();
        let index = points.len();
        points.push(point);
        evaluations += 1;
        match count {
            Some(n) if n == na => a = index,
            Some(n) if n == nb => b = index,
            Some(_) => {
                return Err(error(
                    "FCHEM-NUM-BALANCE",
                    "A refined PT state has an unexpected phase count.",
                ));
            }
            None => {
                stop_reason = "unresolved_midpoint";
                unresolved_pressure = Some(midpoint);
                break;
            }
        }
    }
    let pressures = [points[a].pressure_pa, points[b].pressure_pa];
    let width = relative_width(pressures[0], pressures[1]);
    if stop_reason == "refinement_limit" && width <= RELATIVE_PRESSURE_TOLERANCE {
        stop_reason = "pressure_tolerance";
    }
    Ok(Some(PressureTransitionBracket {
        requested_interval: interval,
        pressures_pa: pressures,
        phase_counts: [na, nb],
        relative_pressure_width: width,
        refinement_evaluations: evaluations,
        stop_reason,
        unresolved_pressure_pa: unresolved_pressure,
    }))
}

// One strongest sampled turn per contiguous two-phase segment. Homogeneous or
// unresolved points break the segment, so a missing beta never becomes zero.
fn dropout_witnesses(points: &[PressurePathPoint]) -> Vec<LiquidDropoutWitness> {
    let mut order: Vec<usize> = (0..points.len()).collect();
    order.sort_by(|a, b| points[*b].pressure_pa.total_cmp(&points[*a].pressure_pa));
    let mut witnesses = Vec::new();
    let mut run = Vec::new();
    for index in order.into_iter().map(Some).chain([None]) {
        if let Some(index) = index {
            if points[index].phase_count() == Some(2)
                && points[index].liquid_fraction_mol().is_some()
            {
                run.push(index);
                continue;
            }
        }
        if let Some(witness) = strongest_turn(points, &run) {
            witnesses.push(witness);
        }
        run.clear();
    }
    witnesses
}
fn strongest_turn(points: &[PressurePathPoint], run: &[usize]) -> Option<LiquidDropoutWitness> {
    let mut best: Option<LiquidDropoutWitness> = None;
    for middle in 1..run.len().saturating_sub(1) {
        let fraction = |i: usize| {
            points[run[i]]
                .liquid_fraction_mol()
                .expect("two-phase segment")
        };
        let before = (0..middle)
            .min_by(|a, b| fraction(*a).total_cmp(&fraction(*b)))
            .unwrap();
        let after = (middle + 1..run.len())
            .min_by(|a, b| fraction(*a).total_cmp(&fraction(*b)))
            .unwrap();
        let liquid_fractions = [fraction(before), fraction(middle), fraction(after)];
        let rise = liquid_fractions[1] - liquid_fractions[0];
        let fall = liquid_fractions[1] - liquid_fractions[2];
        if rise > MINIMUM_DROPOUT_CHANGE
            && fall > MINIMUM_DROPOUT_CHANGE
            && best
                .as_ref()
                .is_none_or(|old| rise.min(fall) > old.rise.min(old.fall))
        {
            let indices = [run[before], run[middle], run[after]];
            best = Some(LiquidDropoutWitness {
                point_indices: indices,
                pressures_pa: indices.map(|i| points[i].pressure_pa),
                liquid_fractions,
                rise,
                fall,
            });
        }
    }
    best
}
fn include_maximum(current: &mut Option<f64>, value: Option<f64>) {
    if let Some(value) = value {
        *current = Some(current.map_or(value.abs(), |old| old.max(value.abs())));
    }
}

pub fn evaluate(
    spec: &PressurePathSpec,
    cancelled: impl FnMut() -> bool,
) -> Result<PressurePathReport, FlashError> {
    let started = Instant::now();
    let spec = spec.canonicalized()?;
    let mut work = Work {
        spec: &spec,
        cancelled,
        started,
        evaluations: 0,
    };
    work.check()?;
    if spec.pressures_pa.len() > spec.controls.max_evaluations {
        return Err(error(
            BUDGET,
            "The requested pressure list already exceeds its shared evaluation allowance.",
        ));
    }
    let mut points = Vec::with_capacity(spec.controls.max_evaluations);
    for (index, pressure) in spec.pressures_pa.iter().enumerate() {
        points.push(work.at(*pressure, Some(index), None)?);
    }
    if points.iter().all(|p| p.result.is_err()) {
        let first = points[0].result.as_ref().unwrap_err();
        return Err(error(
            "FCHEM-NUM-SOLVER-FAILURE",
            format!(
                "Every requested pressure state is unresolved; first refusal {}: {}",
                first.code, first.what
            ),
        ));
    }
    let mut transition_brackets = Vec::new();
    for interval in 0..spec.pressures_pa.len() - 1 {
        if let Some(bracket) = refine(&mut work, &mut points, interval)? {
            transition_brackets.push(bracket);
        }
    }
    if direction(&spec) == "decreasing_pressure" {
        points.sort_by(|a, b| b.pressure_pa.total_cmp(&a.pressure_pa));
    } else {
        points.sort_by(|a, b| a.pressure_pa.total_cmp(&b.pressure_pa));
    }
    let dropout_witnesses = dropout_witnesses(&points);
    let mut audit = PressurePathAudit {
        maximum_material_residual: 0.0,
        maximum_simplex_residual: 0.0,
        maximum_tpd_recompute_residual: 0.0,
        maximum_log_fugacity_residual: None,
        maximum_relative_fugacity_residual: None,
        maximum_rachford_rice_residual: None,
    };
    let mut resolved_points = 0;
    for point in &points {
        work.check()?;
        if let Ok(report) = &point.result {
            resolved_points += 1;
            audit.maximum_material_residual = audit
                .maximum_material_residual
                .max(report.audit.maximum_material_residual.abs());
            audit.maximum_simplex_residual = audit
                .maximum_simplex_residual
                .max(report.audit.maximum_simplex_residual.abs());
            audit.maximum_tpd_recompute_residual = audit
                .maximum_tpd_recompute_residual
                .max(report.audit.maximum_tpd_recompute_residual.abs());
            include_maximum(
                &mut audit.maximum_log_fugacity_residual,
                report.audit.maximum_log_fugacity_residual,
            );
            include_maximum(
                &mut audit.maximum_relative_fugacity_residual,
                report.audit.maximum_relative_fugacity_residual,
            );
            include_maximum(
                &mut audit.maximum_rachford_rice_residual,
                report.audit.rachford_rice_residual,
            );
        }
    }
    if [
        audit.maximum_material_residual,
        audit.maximum_simplex_residual,
        audit.maximum_tpd_recompute_residual,
    ]
    .into_iter()
    .chain(
        [
            audit.maximum_log_fugacity_residual,
            audit.maximum_relative_fugacity_residual,
            audit.maximum_rachford_rice_residual,
        ]
        .into_iter()
        .flatten(),
    )
    .any(|value| !value.is_finite() || value.abs() > PRESSURE_PATH_AUDIT_TOLERANCE)
    {
        return Err(error(
            "FCHEM-NUM-BALANCE",
            "An aggregated pressure-path audit exceeds the declared finite residual tolerance.",
        ));
    }
    work.check()?;
    let evaluations = work.evaluations;
    let unresolved_points = points.len() - resolved_points;
    let requested_points = spec.pressures_pa.len();
    Ok(PressurePathReport {
        spec,
        points,
        transition_brackets,
        dropout_witnesses,
        audit,
        evaluations,
        requested_points,
        resolved_points,
        unresolved_points,
    })
}

fn number(value: f64) -> String {
    if value == 0.0 {
        "0".into()
    } else {
        value.to_string()
    }
}
fn optional(value: Option<f64>) -> String {
    value.map_or("null".into(), number)
}
fn optional_index(value: Option<usize>) -> String {
    value.map_or("null".into(), |i| i.to_string())
}
fn numbers(values: &[f64]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .copied()
            .map(number)
            .collect::<Vec<_>>()
            .join(",")
    )
}
fn quoted(value: &str) -> String {
    json_escape(value)
}
fn object(fields: &[(&str, String)]) -> String {
    format!(
        "{{{}}}",
        fields
            .iter()
            .map(|(k, v)| format!("{}:{v}", quoted(k)))
            .collect::<Vec<_>>()
            .join(",")
    )
}
fn objects(values: impl Iterator<Item = String>) -> String {
    format!("[{}]", values.collect::<Vec<_>>().join(","))
}

impl PressurePathReport {
    pub fn to_json(&self) -> String {
        let points = objects(self.points.iter().map(|p| {
            object(&[
                ("pressure_pa", number(p.pressure_pa)),
                ("requested_index", optional_index(p.requested_index)),
                (
                    "refinement_of_requested_interval",
                    optional_index(p.refinement_of_requested_interval),
                ),
                ("status", quoted(p.status())),
                ("phase_count", optional_index(p.phase_count())),
                ("liquid_fraction_mol", optional(p.liquid_fraction_mol())),
                (
                    "equilibrium",
                    p.result
                        .as_ref()
                        .map_or_else(|_| "null".into(), FlashReport::to_json),
                ),
                (
                    "refusal",
                    p.result.as_ref().err().map_or_else(
                        || "null".into(),
                        |r| {
                            object(&[
                                ("code", quoted(r.code)),
                                ("what", quoted(&r.what)),
                                ("fix", quoted(r.fix)),
                            ])
                        },
                    ),
                ),
            ])
        }));
        let brackets = objects(self.transition_brackets.iter().map(|b| {
            object(&[
                ("requested_interval", b.requested_interval.to_string()),
                ("pressures_pa", numbers(&b.pressures_pa)),
                (
                    "phase_counts",
                    format!("[{},{}]", b.phase_counts[0], b.phase_counts[1]),
                ),
                ("relative_pressure_width", number(b.relative_pressure_width)),
                (
                    "refinement_evaluations",
                    b.refinement_evaluations.to_string(),
                ),
                ("stop_reason", quoted(b.stop_reason)),
                ("unresolved_pressure_pa", optional(b.unresolved_pressure_pa)),
            ])
        }));
        let witnesses = objects(self.dropout_witnesses.iter().map(|w| {
            object(&[
                (
                    "point_indices",
                    format!(
                        "[{},{},{}]",
                        w.point_indices[0], w.point_indices[1], w.point_indices[2]
                    ),
                ),
                ("pressures_pa", numbers(&w.pressures_pa)),
                ("liquid_fractions", numbers(&w.liquid_fractions)),
                ("rise", number(w.rise)),
                ("fall", number(w.fall)),
            ])
        }));
        object(&[
            ("schema", quoted("fchem.peng-robinson-pressure-path.v1")),
            ("claim_class", quoted("Estimated")),
            ("admitted", "false".into()),
            ("grants", "[]".into()),
            (
                "input",
                self.spec
                    .canonical_json()
                    .expect("validated immutable report specification"),
            ),
            ("temperature_k", number(self.spec.flash.temperature_k)),
            ("direction", quoted(direction(&self.spec))),
            (
                "sampling_status",
                quoted(if self.unresolved_points == 0 {
                    "all_sampled_states_resolved"
                } else {
                    "partial_unresolved"
                }),
            ),
            ("requested_points", self.requested_points.to_string()),
            ("resolved_points", self.resolved_points.to_string()),
            ("unresolved_points", self.unresolved_points.to_string()),
            ("evaluations", self.evaluations.to_string()),
            ("points", points),
            ("transition_brackets", brackets),
            ("dropout_witnesses", witnesses),
            (
                "dropout_status",
                quoted(if self.dropout_witnesses.is_empty() {
                    "no_sampled_liquid_rise_then_fall_witness"
                } else {
                    "sampled_liquid_dropout_rise_then_fall_observed"
                }),
            ),
            (
                "audit",
                object(&[
                    (
                        "maximum_material_residual",
                        number(self.audit.maximum_material_residual),
                    ),
                    (
                        "maximum_simplex_residual",
                        number(self.audit.maximum_simplex_residual),
                    ),
                    (
                        "maximum_tpd_recompute_residual",
                        number(self.audit.maximum_tpd_recompute_residual),
                    ),
                    (
                        "maximum_log_fugacity_residual",
                        optional(self.audit.maximum_log_fugacity_residual),
                    ),
                    (
                        "maximum_relative_fugacity_residual",
                        optional(self.audit.maximum_relative_fugacity_residual),
                    ),
                    (
                        "maximum_rachford_rice_residual",
                        optional(self.audit.maximum_rachford_rice_residual),
                    ),
                    ("tolerance", number(PRESSURE_PATH_AUDIT_TOLERANCE)),
                ]),
            ),
            (
                "scope",
                quoted(
                    "Independent isothermal fixed-feed PR equilibrium queries; a pressure path is not a dynamic depressurization process or material-withdrawal trajectory.",
                ),
            ),
            (
                "transition_interpretation",
                quoted(
                    "Finite sampled phase-count transitions and their numerical brackets; no proof of a unique boundary, hidden transition absence, or complete phase envelope.",
                ),
            ),
            (
                "dropout_interpretation",
                quoted(
                    "Three resolved two-phase states with descending pressures and liquid fraction rising then falling within one contiguous sampled two-phase segment; neither the mixture critical temperature nor the cricondentherm is identified.",
                ),
            ),
            (
                "homogeneous_interpretation",
                quoted(
                    "A screened homogeneous state has no assigned liquid/vapor phase fraction; its null liquid fraction is not zero.",
                ),
            ),
            (
                "stability_evidence",
                quoted(
                    "Unchanged finite upstream PR stability screen and independent flash audits; no global-minimum or three-phase certificate; all parameter accuracy remains caller declared.",
                ),
            ),
        ])
    }
}

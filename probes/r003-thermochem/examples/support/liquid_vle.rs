//! Binary, fixed-temperature modified-Raoult VLE for the off-graph workbench.
//!
//! Activities, their Jacobians, vapor pressures and K-values come from the
//! unchanged pinned FrankenSim owners. This module only assembles their results,
//! screens liquid stability, brackets composition roots and audits witnesses.
//! All outputs remain Estimated. A finite scan is not a root-completeness or
//! global-minimum certificate; heterogeneous three-phase equilibrium is omitted.

use std::time::Instant;

use fs_math::det::ln;
use fs_qty::{Pressure, Temperature};
use fs_thermochem::solution::{
    ExcessGibbsErrorV1, ExcessGibbsModelV1, ModifiedRaoultVleV1, VaporPressureLawV1,
};

use crate::liquid_equilibrium::{self, LleControls, LleReport};
use crate::liquid_mix::{
    BinaryLiquid, LiquidMixError, LiquidMixSpec, PreparedExcessModel, prepare_excess_model,
};
use crate::mini_json::json_escape;

pub const VLE_AUDIT_TOLERANCE: f64 = 1e-10;
pub const MAX_VLE_SAMPLES: usize = 1001;
pub const ROOT_SCAN_INTERVALS: usize = 1024;
const MAX_ROOT_ITERATIONS: usize = 96;
const MAX_AZEOTROPE_CANDIDATES: usize = 32;
const MAX_MODEL_EVALUATIONS: usize = 100_000;
const MAX_WALL_SECONDS: f64 = 15.0;
const INTERIOR_MARGIN: f64 = 1e-8;
const ROOT_X_TOLERANCE: f64 = 2e-13;
const ROOT_LOG_TOLERANCE: f64 = 1e-12;
const ISOLATION_SLOPE_TOLERANCE: f64 = 1e-6;
const TANGENTIAL_ROOT_RESOLUTION: f64 = 1e-8;

#[derive(Clone, Debug, PartialEq)]
pub struct LiquidVleError {
    pub code: &'static str,
    pub what: String,
    pub fix: &'static str,
}

impl std::fmt::Display for LiquidVleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.what)
    }
}
impl std::error::Error for LiquidVleError {}
impl From<LiquidMixError> for LiquidVleError {
    fn from(value: LiquidMixError) -> Self {
        Self {
            code: value.code,
            what: value.what,
            fix: value.fix,
        }
    }
}
fn error(code: &'static str, what: impl Into<String>) -> LiquidVleError {
    LiquidVleError {
        code,
        what: what.into(),
        fix: "Supply explicit supported binary liquid and saturation-pressure parameters; unresolved or heterogeneous states are not homogeneous VLE witnesses.",
    }
}
fn owner_error(value: ExcessGibbsErrorV1) -> LiquidVleError {
    let code = match value {
        ExcessGibbsErrorV1::Cancelled => "FCHEM-WK-BUDGET",
        ExcessGibbsErrorV1::Unrepresentable(_) => "FCHEM-NUM-NONFINITE",
        ExcessGibbsErrorV1::ConvergenceFailed { .. } => "FCHEM-NUM-SOLVER-FAILURE",
        _ => "FCHEM-CLM-OUT-OF-REGIME",
    };
    error(code, value.to_string())
}
fn number(value: f64) -> String {
    if value == 0.0 {
        "0".into()
    } else {
        value.to_string()
    }
}
fn pair(values: [f64; 2]) -> String {
    format!("[{},{}]", number(values[0]), number(values[1]))
}

/// Caller-supplied natural-log SI Antoine law: ln(Psat/Pa) = a - b_k/(T+c_k).
/// Source text declares provenance; it does not establish empirical validity.
#[derive(Clone, Debug, PartialEq)]
pub struct AntoineVaporPressure {
    pub species: String,
    pub source: String,
    pub a: f64,
    pub b_k: f64,
    pub c_k: f64,
    pub temperature_range_k: [f64; 2],
}
impl AntoineVaporPressure {
    fn owner(&self) -> Result<VaporPressureLawV1, LiquidVleError> {
        if self.source.trim().is_empty()
            || self.source.len() > 2048
            || self.source.chars().any(char::is_control)
        {
            return Err(error(
                "FCHEM-IO-SCHEMA-INVALID",
                "Each vapor-pressure law needs a printable source declaration of 1..=2048 bytes.",
            ));
        }
        VaporPressureLawV1::antoine_si_ln_pa(
            self.a,
            self.b_k,
            self.c_k,
            Temperature::new(self.temperature_range_k[0]),
            Temperature::new(self.temperature_range_k[1]),
        )
        .map_err(owner_error)
    }
    fn to_json(&self) -> String {
        format!(
            "{{\"species\":{},\"source\":{},\"a\":{},\"b_k\":{},\"c_k\":{},\"temperature_range_k\":{}}}",
            json_escape(&self.species),
            json_escape(&self.source),
            number(self.a),
            number(self.b_k),
            number(self.c_k),
            pair(self.temperature_range_k)
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BinaryVleSpec {
    pub liquid: LiquidMixSpec,
    pub vapor_pressures: Vec<AntoineVaporPressure>,
    pub pressure_range_pa: [f64; 2],
    pub samples: usize,
}
impl BinaryVleSpec {
    pub fn canonicalized(&self) -> Result<Self, LiquidVleError> {
        let liquid = self.liquid.canonicalized()?;
        if liquid.species.len() != 2 || self.vapor_pressures.len() != 2 {
            return Err(error(
                "FCHEM-CLM-OUT-OF-REGIME",
                "Binary VLE requires exactly two species and two species-bound vapor-pressure laws.",
            ));
        }
        // Validate the actual owner, including NRTL/UNIQUAC-only scope.
        prepare_excess_model(&liquid)?;
        if !(3..=MAX_VLE_SAMPLES).contains(&self.samples) {
            return Err(error(
                "FCHEM-WK-BUDGET",
                format!("VLE samples must lie in 3..={MAX_VLE_SAMPLES}."),
            ));
        }
        let [lo, hi] = self.pressure_range_pa;
        if !lo.is_finite() || !hi.is_finite() || lo <= 0.0 || hi < lo {
            return Err(error(
                "FCHEM-CLM-OUT-OF-REGIME",
                "VLE pressure support must be a finite positive closed interval.",
            ));
        }
        let mut laws = self.vapor_pressures.clone();
        laws.sort_by(|a, b| a.species.cmp(&b.species));
        if laws.iter().map(|p| &p.species).ne(liquid.species.iter()) {
            return Err(error(
                "FCHEM-ID-COMPOSITION-UNCLOSED",
                "Vapor-pressure species must match the canonical liquid axis exactly, without duplicates or omissions.",
            ));
        }
        for law in &laws {
            let point = law
                .owner()?
                .evaluate(Temperature::new(liquid.temperature_k))
                .map_err(owner_error)?;
            if !point.pressure_pa.is_finite() || point.pressure_pa <= 0.0 {
                return Err(error(
                    "FCHEM-NUM-NONFINITE",
                    "Saturation pressures must be finite and strictly positive for this two-volatile-component VLE model.",
                ));
            }
        }
        Ok(Self {
            liquid,
            vapor_pressures: laws,
            pressure_range_pa: self.pressure_range_pa,
            samples: self.samples,
        })
    }
    pub fn canonical_json(&self) -> Result<String, LiquidVleError> {
        let spec = self.canonicalized()?;
        Ok(format!(
            "{{\"kind\":\"vle\",\"liquid\":{},\"vapor_pressures\":[{}],\"pressure_range_pa\":{},\"samples\":{},\"solver_controls\":{}}}",
            spec.liquid.canonical_json()?,
            spec.vapor_pressures
                .iter()
                .map(AntoineVaporPressure::to_json)
                .collect::<Vec<_>>()
                .join(","),
            pair(spec.pressure_range_pa),
            spec.samples,
            controls_json()
        ))
    }
}

/// Every hard numerical control is included in the reproducible request identity.
pub fn controls_json() -> String {
    format!(
        "{{\"owner_revision\":\"dca8bbb841e4f1303660983800cd6b8f6343fa16\",\"maximum_samples\":{MAX_VLE_SAMPLES},\"root_scan_intervals\":{ROOT_SCAN_INTERVALS},\"maximum_root_iterations\":{MAX_ROOT_ITERATIONS},\"maximum_azeotrope_candidates\":{MAX_AZEOTROPE_CANDIDATES},\"maximum_model_evaluations\":{MAX_MODEL_EVALUATIONS},\"maximum_wall_seconds\":{MAX_WALL_SECONDS},\"interior_margin\":{INTERIOR_MARGIN},\"root_composition_tolerance\":{ROOT_X_TOLERANCE},\"root_log_relative_volatility_tolerance\":{ROOT_LOG_TOLERANCE},\"isolation_slope_tolerance\":{ISOLATION_SLOPE_TOLERANCE},\"tangential_root_resolution\":{TANGENTIAL_ROOT_RESOLUTION},\"audit_tolerance\":{VLE_AUDIT_TOLERANCE},\"liquid_screen\":{}}}",
        LleControls::default().canonical_json()
    )
}

#[derive(Clone, Debug, PartialEq)]
pub struct VleState {
    pub liquid_mole_fractions: [f64; 2],
    pub vapor_mole_fractions: [f64; 2],
    pub pressure_pa: f64,
    pub k_values: [f64; 2],
    pub ln_gamma: [f64; 2],
    pub log_fugacity_residuals: [f64; 2],
    pub bubble_sum_residual: f64,
    pub vapor_simplex_residual: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct VleCurvePoint {
    pub liquid_mole_fractions: [f64; 2],
    pub liquid_stability: &'static str,
    pub equilibrium: Option<VleState>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Azeotrope {
    pub equilibrium: VleState,
    pub log_relative_volatility_residual: f64,
    pub relative_volatility_slope: f64,
    pub maximum_composition_residual: f64,
    pub numerical_bracket: [f64; 2],
}
#[derive(Clone, Debug, PartialEq)]
pub struct ExcludedAzeotrope {
    pub liquid_mole_fractions: [f64; 2],
    pub reason: &'static str,
    pub log_relative_volatility_residual: f64,
}
pub struct BinaryVleReport {
    pub specification: String,
    pub species: Vec<String>,
    pub temperature_k: f64,
    pub saturation_pressures_pa: [f64; 2],
    pub points: Vec<VleCurvePoint>,
    pub azeotropes: Vec<Azeotrope>,
    pub excluded_azeotropes: Vec<ExcludedAzeotrope>,
    pub maximum_log_fugacity_residual: f64,
    pub maximum_bubble_sum_residual: f64,
    pub maximum_vapor_simplex_residual: f64,
    pub maximum_azeotrope_composition_residual: f64,
    pub liquid_stability: LleReport,
    pub evaluations: usize,
}

struct Work<C> {
    cancelled: C,
    started: Instant,
    evaluations: usize,
}
impl<C: FnMut() -> bool> Work<C> {
    fn stopped(&mut self) -> bool {
        (self.cancelled)() || self.started.elapsed().as_secs_f64() > MAX_WALL_SECONDS
    }
    fn check(&mut self) -> Result<(), LiquidVleError> {
        if self.stopped() {
            Err(error(
                "FCHEM-WK-BUDGET",
                "VLE request cancelled or its wall-time budget expired.",
            ))
        } else {
            Ok(())
        }
    }
    fn charge(&mut self) -> Result<(), LiquidVleError> {
        self.check()?;
        if self.evaluations >= MAX_MODEL_EVALUATIONS {
            return Err(error(
                "FCHEM-WK-BUDGET",
                "VLE model-evaluation budget exhausted.",
            ));
        }
        self.evaluations += 1;
        Ok(())
    }
}
#[derive(Clone, Copy)]
struct Volatility {
    x: f64,
    value: f64,
    slope: f64,
}
struct VleOracle {
    owner: ModifiedRaoultVleV1<PreparedExcessModel>,
    temperature: Temperature,
    saturation_pressures_pa: [f64; 2],
    pressure_range_pa: [f64; 2],
    log_pressure_ratio: f64,
}
impl VleOracle {
    fn volatility<C: FnMut() -> bool>(
        &self,
        x: f64,
        work: &mut Work<C>,
    ) -> Result<Volatility, LiquidVleError> {
        work.charge()?;
        let evaluation = self
            .owner
            .model()
            .evaluate(self.temperature, &[x, 1.0 - x])
            .map_err(owner_error)?;
        let gamma = evaluation.ln_activity_coefficients();
        let jacobian = evaluation.d_ln_gamma_dx();
        let value = gamma[0] - gamma[1] + self.log_pressure_ratio;
        let slope = jacobian[0] - jacobian[1] - jacobian[2] + jacobian[3];
        if !value.is_finite() || !slope.is_finite() {
            return Err(error(
                "FCHEM-NUM-NONFINITE",
                "Relative volatility or its analytic simplex derivative is not representable.",
            ));
        }
        Ok(Volatility { x, value, slope })
    }
    fn bubble<C: FnMut() -> bool>(
        &self,
        x: f64,
        work: &mut Work<C>,
    ) -> Result<VleState, LiquidVleError> {
        let composition = [x, 1.0 - x];
        let reference_pressure =
            self.saturation_pressures_pa[0].max(self.saturation_pressures_pa[1]);
        work.charge()?;
        let reference = self
            .owner
            .k_values(
                self.temperature,
                Pressure::new(reference_pressure),
                &composition,
            )
            .map_err(owner_error)?;
        let pressure = reference_pressure * reference.sum_kx;
        if !pressure.is_finite() || pressure <= 0.0 {
            return Err(error(
                "FCHEM-NUM-NONFINITE",
                "Bubble pressure cannot be represented as a finite positive pressure.",
            ));
        }
        if pressure < self.pressure_range_pa[0] || pressure > self.pressure_range_pa[1] {
            return Err(error(
                "FCHEM-CLM-OUT-OF-REGIME",
                format!(
                    "Bubble pressure {pressure} Pa at x={x} lies outside the declared pressure support."
                ),
            ));
        }
        // Re-evaluate the owner at the solved pressure; audit this fresh result.
        work.charge()?;
        let result = self
            .owner
            .k_values(self.temperature, Pressure::new(pressure), &composition)
            .map_err(owner_error)?;
        let vapor = [result.vapor_y_normalized[0], result.vapor_y_normalized[1]];
        let gamma = [
            result.excess_gibbs.ln_activity_coefficients()[0],
            result.excess_gibbs.ln_activity_coefficients()[1],
        ];
        let k_values = [result.k_values[0], result.k_values[1]];
        let mut residuals = [0.0; 2];
        for i in 0..2 {
            if !vapor[i].is_finite()
                || vapor[i] < 0.0
                || !k_values[i].is_finite()
                || k_values[i] <= 0.0
                || !gamma[i].is_finite()
            {
                return Err(error(
                    "FCHEM-NUM-NONFINITE",
                    "VLE composition, activity or K-value is invalid.",
                ));
            }
            if composition[i] == 0.0 {
                if vapor[i] != 0.0 {
                    return Err(error(
                        "FCHEM-NUM-BALANCE",
                        "An absent liquid component acquired a nonzero vapor fraction.",
                    ));
                }
            } else {
                if vapor[i] <= 0.0 {
                    return Err(error(
                        "FCHEM-NUM-NONFINITE",
                        "A present component underflowed to zero vapor fraction.",
                    ));
                }
                residuals[i] = ln(vapor[i]) + ln(pressure)
                    - ln(composition[i])
                    - gamma[i]
                    - ln(self.saturation_pressures_pa[i]);
            }
        }
        let bubble_sum_residual = result.sum_kx - 1.0;
        let vapor_simplex_residual = vapor[0] + vapor[1] - 1.0;
        if residuals
            .iter()
            .chain([&bubble_sum_residual, &vapor_simplex_residual])
            .any(|r| !r.is_finite() || r.abs() > VLE_AUDIT_TOLERANCE)
        {
            return Err(error(
                "FCHEM-NUM-BALANCE",
                "Fresh VLE fugacity, bubble-sum or vapor-simplex audit failed.",
            ));
        }
        Ok(VleState {
            liquid_mole_fractions: composition,
            vapor_mole_fractions: vapor,
            pressure_pa: pressure,
            k_values,
            ln_gamma: gamma,
            log_fugacity_residuals: residuals,
            bubble_sum_residual,
            vapor_simplex_residual,
        })
    }
}

fn opposite(a: f64, b: f64) -> bool {
    (a < 0.0 && b > 0.0) || (a > 0.0 && b < 0.0)
}

/// A finite interval bracket is retained; its width is not a certified error bar.
fn bisect<C: FnMut() -> bool>(
    oracle: &VleOracle,
    mut left: Volatility,
    mut right: Volatility,
    derivative: bool,
    work: &mut Work<C>,
) -> Result<(Volatility, [f64; 2]), LiquidVleError> {
    let select = |p: Volatility| if derivative { p.slope } else { p.value };
    if !opposite(select(left), select(right)) {
        return Err(error(
            "FCHEM-NUM-SOLVER-FAILURE",
            "Root refinement requires a strict sign bracket.",
        ));
    }
    for _ in 0..MAX_ROOT_ITERATIONS {
        let middle = oracle.volatility(left.x + (right.x - left.x) * 0.5, work)?;
        if select(middle) == 0.0 || right.x - left.x <= ROOT_X_TOLERANCE {
            return Ok((middle, [left.x, right.x]));
        }
        if opposite(select(left), select(middle)) {
            right = middle;
        } else {
            left = middle;
        }
    }
    Err(error(
        "FCHEM-WK-BUDGET",
        "Azeotrope refinement exhausted its iteration bound.",
    ))
}
fn root_candidates<C: FnMut() -> bool>(
    oracle: &VleOracle,
    work: &mut Work<C>,
) -> Result<Vec<(Volatility, [f64; 2])>, LiquidVleError> {
    let mut grid = Vec::with_capacity(ROOT_SCAN_INTERVALS + 1);
    for i in 0..=ROOT_SCAN_INTERVALS {
        let x =
            INTERIOR_MARGIN + (1.0 - 2.0 * INTERIOR_MARGIN) * i as f64 / ROOT_SCAN_INTERVALS as f64;
        grid.push(oracle.volatility(x, work)?);
    }
    if grid.iter().all(|p| p.value.abs() <= ROOT_LOG_TOLERANCE) {
        return Err(error(
            "FCHEM-PHASE-NONISOLATED-AZEOTROPE",
            "Relative volatility is indistinguishable from unity across the finite screen; an isolated azeotrope cannot be claimed (including identical-component/ideal equal-volatility limits).",
        ));
    }
    let mut found = Vec::new();
    for (i, point) in grid.iter().enumerate() {
        // A merely small residual is not a distinct root: at small nonzero
        // slopes it can be far from the neighboring sign-bracket root. Exact
        // sampled zeros have no strict sign bracket, so retain only those here.
        if point.value == 0.0 {
            let lo = grid[i.saturating_sub(1)].x;
            let hi = grid[(i + 1).min(ROOT_SCAN_INTERVALS)].x;
            found.push((*point, [lo, hi]));
        }
    }
    for edge in grid.windows(2) {
        let [left, right] = [edge[0], edge[1]];
        if opposite(left.value, right.value) {
            found.push(bisect(oracle, left, right, false, work)?);
        } else if opposite(left.slope, right.slope) {
            let (extremum, _) = bisect(oracle, left, right, true, work)?;
            if extremum.value.abs() <= TANGENTIAL_ROOT_RESOLUTION {
                return Err(error(
                    "FCHEM-PHASE-AZEOTROPE-UNRESOLVED",
                    "A tangential or coalescing relative-volatility root is unresolved at the declared resolution.",
                ));
            }
            if opposite(left.value, extremum.value) {
                found.push(bisect(oracle, left, extremum, false, work)?);
            }
            if opposite(extremum.value, right.value) {
                found.push(bisect(oracle, extremum, right, false, work)?);
            }
        }
        if found.len() > 2 * MAX_AZEOTROPE_CANDIDATES {
            return Err(error(
                "FCHEM-WK-BUDGET",
                "Too many root candidates for the bounded VLE search.",
            ));
        }
    }
    found.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
    let mut roots: Vec<(Volatility, [f64; 2])> = Vec::new();
    for candidate in found {
        let point = candidate.0;
        if point.x <= INTERIOR_MARGIN || point.x >= 1.0 - INTERIOR_MARGIN {
            continue;
        }
        if point.value.abs() > VLE_AUDIT_TOLERANCE || point.slope.abs() < ISOLATION_SLOPE_TOLERANCE
        {
            return Err(error(
                "FCHEM-PHASE-AZEOTROPE-UNRESOLVED",
                "An interior root failed its independent residual or isolation-slope requirement.",
            ));
        }
        if let Some(last) = roots.last_mut() {
            if (point.x - last.0.x).abs() <= 4.0 * ROOT_X_TOLERANCE {
                if point.value.abs() < last.0.value.abs() {
                    *last = candidate;
                }
                continue;
            }
        }
        roots.push(candidate);
    }
    if roots.len() > MAX_AZEOTROPE_CANDIDATES {
        return Err(error(
            "FCHEM-WK-BUDGET",
            "Too many distinct azeotrope candidates.",
        ));
    }
    Ok(roots)
}

/// Paired bubble-pressure/liquid-x and dew-pressure/vapor-y curves at fixed T.
/// Homogeneous roots are screened against the liquid common-tangent report.
pub fn evaluate(
    spec: &BinaryVleSpec,
    cancelled: impl FnMut() -> bool,
) -> Result<BinaryVleReport, LiquidVleError> {
    let mut work = Work {
        cancelled,
        started: Instant::now(),
        evaluations: 0,
    };
    work.check()?;
    let spec = spec.canonicalized()?;
    let liquid = BinaryLiquid::new(&spec.liquid)?;
    let liquid_stability =
        liquid_equilibrium::screen(&liquid, &LleControls::default(), || work.stopped())?;
    work.evaluations = liquid_stability.stats.evaluations;
    work.check()?;
    let laws = spec
        .vapor_pressures
        .iter()
        .map(AntoineVaporPressure::owner)
        .collect::<Result<Vec<_>, _>>()?;
    let temperature = Temperature::new(spec.liquid.temperature_k);
    let saturation_pressures_pa = [
        laws[0]
            .evaluate(temperature)
            .map_err(owner_error)?
            .pressure_pa,
        laws[1]
            .evaluate(temperature)
            .map_err(owner_error)?
            .pressure_pa,
    ];
    let oracle = VleOracle {
        owner: ModifiedRaoultVleV1::new(prepare_excess_model(&spec.liquid)?, laws)
            .map_err(owner_error)?,
        temperature,
        saturation_pressures_pa,
        pressure_range_pa: spec.pressure_range_pa,
        log_pressure_ratio: ln(saturation_pressures_pa[0]) - ln(saturation_pressures_pa[1]),
    };
    let mut points = Vec::with_capacity(spec.samples);
    for i in 0..spec.samples {
        let x = i as f64 / (spec.samples - 1) as f64;
        work.charge()?;
        let point = liquid.at(x)?;
        let status = liquid_stability.homogeneous_stability_at(&point);
        let equilibrium = if liquid_stability.homogeneous_allowed(&point) {
            Some(oracle.bubble(x, &mut work)?)
        } else {
            None
        };
        points.push(VleCurvePoint {
            liquid_mole_fractions: [x, 1.0 - x],
            liquid_stability: status,
            equilibrium,
        });
    }
    let candidates = root_candidates(&oracle, &mut work)?;
    let mut azeotropes = Vec::new();
    let mut excluded_azeotropes = Vec::new();
    for (root, bracket) in candidates {
        work.charge()?;
        let liquid_point = liquid.at(root.x)?;
        let status = liquid_stability.homogeneous_stability_at(&liquid_point);
        // A coexistence endpoint has a second stable liquid; its possible
        // three-phase vapor equilibrium is outside homogeneous VLE scope.
        if !liquid_stability.homogeneous_allowed(&liquid_point) || status == "coexistence_endpoint"
        {
            excluded_azeotropes.push(ExcludedAzeotrope {
                liquid_mole_fractions: [root.x, 1.0 - root.x],
                reason: status,
                log_relative_volatility_residual: root.value,
            });
            continue;
        }
        let equilibrium = oracle.bubble(root.x, &mut work)?;
        let composition_residual = (equilibrium.liquid_mole_fractions[0]
            - equilibrium.vapor_mole_fractions[0])
            .abs()
            .max(
                (equilibrium.liquid_mole_fractions[1] - equilibrium.vapor_mole_fractions[1]).abs(),
            );
        if composition_residual > VLE_AUDIT_TOLERANCE {
            return Err(error(
                "FCHEM-NUM-BALANCE",
                "Fresh azeotrope composition equality audit failed.",
            ));
        }
        azeotropes.push(Azeotrope {
            equilibrium,
            log_relative_volatility_residual: root.value,
            relative_volatility_slope: root.slope,
            maximum_composition_residual: composition_residual,
            numerical_bracket: bracket,
        });
    }
    let mut maximum_log_fugacity_residual: f64 = 0.0;
    let mut maximum_bubble_sum_residual: f64 = 0.0;
    let mut maximum_vapor_simplex_residual: f64 = 0.0;
    for state in points
        .iter()
        .filter_map(|p| p.equilibrium.as_ref())
        .chain(azeotropes.iter().map(|a| &a.equilibrium))
    {
        for r in state.log_fugacity_residuals {
            maximum_log_fugacity_residual = maximum_log_fugacity_residual.max(r.abs());
        }
        maximum_bubble_sum_residual =
            maximum_bubble_sum_residual.max(state.bubble_sum_residual.abs());
        maximum_vapor_simplex_residual =
            maximum_vapor_simplex_residual.max(state.vapor_simplex_residual.abs());
    }
    let maximum_azeotrope_composition_residual = azeotropes
        .iter()
        .map(|a| a.maximum_composition_residual)
        .fold(0.0, f64::max);
    work.check()?;
    Ok(BinaryVleReport {
        specification: spec.canonical_json()?,
        species: spec.liquid.species,
        temperature_k: spec.liquid.temperature_k,
        saturation_pressures_pa,
        points,
        azeotropes,
        excluded_azeotropes,
        maximum_log_fugacity_residual,
        maximum_bubble_sum_residual,
        maximum_vapor_simplex_residual,
        maximum_azeotrope_composition_residual,
        liquid_stability,
        evaluations: work.evaluations,
    })
}

impl VleState {
    fn to_json(&self) -> String {
        format!(
            "{{\"liquid_mole_fractions\":{},\"vapor_mole_fractions\":{},\"pressure_pa\":{},\"k_values\":{},\"ln_gamma\":{},\"log_fugacity_residuals\":{},\"bubble_sum_residual\":{},\"vapor_simplex_residual\":{}}}",
            pair(self.liquid_mole_fractions),
            pair(self.vapor_mole_fractions),
            number(self.pressure_pa),
            pair(self.k_values),
            pair(self.ln_gamma),
            pair(self.log_fugacity_residuals),
            number(self.bubble_sum_residual),
            number(self.vapor_simplex_residual)
        )
    }
}
impl BinaryVleReport {
    pub fn to_json(&self) -> String {
        let points = self
            .points
            .iter()
            .map(|p| {
                format!(
                    "{{\"liquid_mole_fractions\":{},\"liquid_stability\":{},\"equilibrium\":{}}}",
                    pair(p.liquid_mole_fractions),
                    json_escape(p.liquid_stability),
                    p.equilibrium
                        .as_ref()
                        .map(VleState::to_json)
                        .unwrap_or_else(|| "null".into())
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let azeotropes = self.azeotropes.iter().map(|a| format!(
            "{{\"equilibrium\":{},\"log_relative_volatility_residual\":{},\"relative_volatility_slope\":{},\"maximum_composition_residual\":{},\"numerical_bracket\":{}}}",
            a.equilibrium.to_json(), number(a.log_relative_volatility_residual), number(a.relative_volatility_slope),
            number(a.maximum_composition_residual), pair(a.numerical_bracket)
        )).collect::<Vec<_>>().join(",");
        let excluded = self.excluded_azeotropes.iter().map(|a| format!(
            "{{\"liquid_mole_fractions\":{},\"reason\":{},\"log_relative_volatility_residual\":{}}}",
            pair(a.liquid_mole_fractions), json_escape(a.reason), number(a.log_relative_volatility_residual)
        )).collect::<Vec<_>>().join(",");
        let search_status = if self.azeotropes.is_empty() {
            "no_screened_homogeneous_isolated_root_witnessed"
        } else {
            "screened_homogeneous_isolated_roots_observed"
        };
        let azeotrope_residual = if self.azeotropes.is_empty() {
            "null".into()
        } else {
            number(self.maximum_azeotrope_composition_residual)
        };
        format!(
            "{{\"schema\":\"fchem.binary-vle-isotherm.v1\",\"claim_level\":\"Estimated\",\"admitted\":false,\"grants\":[],\"specification\":{},\"solver_controls\":{},\"species\":[{}],\"temperature_k\":{},\"saturation_pressures_pa\":{},\"curve_semantics\":\"Each retained x,y,P pair parameterizes bubble P(x) and dew P(y); no single-valued inverse or heterogeneous three-phase curve is asserted.\",\"points\":[{}],\"azeotropes\":[{}],\"excluded_azeotropes\":[{}],\"search_status\":{},\"audits\":{{\"maximum_log_fugacity_residual\":{},\"maximum_bubble_sum_residual\":{},\"maximum_vapor_simplex_residual\":{},\"maximum_azeotrope_composition_residual\":{},\"tolerance\":{}}},\"liquid_stability\":{},\"model_evaluations\":{},\"limitations\":[\"Ideal vapor and modified Raoult law; no real-gas fugacity or Poynting correction.\",\"Caller-declared parameters and source labels do not establish calibration or measured-data admission.\",\"Finite composition and tangent screens do not certify global stability or root completeness; no witnessed root is not a no-azeotrope theorem.\",\"Pure endpoints and roots inside the declared endpoint exclusion margin are not isolated azeotropes.\",\"Excluded two-liquid/coexistence states require a separate heterogeneous three-phase treatment.\",\"Reaction, electrolytes, precipitation and network/polymer physics are outside this model.\"]}}",
            self.specification,
            controls_json(),
            self.species
                .iter()
                .map(|s| json_escape(s))
                .collect::<Vec<_>>()
                .join(","),
            number(self.temperature_k),
            pair(self.saturation_pressures_pa),
            points,
            azeotropes,
            excluded,
            json_escape(search_status),
            number(self.maximum_log_fugacity_residual),
            number(self.maximum_bubble_sum_residual),
            number(self.maximum_vapor_simplex_residual),
            azeotrope_residual,
            number(VLE_AUDIT_TOLERANCE),
            self.liquid_stability.to_json(),
            self.evaluations
        )
    }
}

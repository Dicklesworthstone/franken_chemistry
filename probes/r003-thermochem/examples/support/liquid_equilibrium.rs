//! Bounded binary coexistence over the unchanged upstream liquid laws.
//! Convex-envelope seeds, equal chemical potentials and a fresh finite support
//! screen give an Estimated numerical result, never a global-stability proof.
#![forbid(unsafe_code)]

use crate::liquid_mix::{BinaryLiquid, BinaryLiquidPoint, LiquidMixError, LiquidMixSpec};
use crate::mini_json::json_escape;
use fs_math::det::{exp, ln};
use std::time::Instant;

pub const LLE_AUDIT_TOLERANCE: f64 = 1e-10;
pub const MINIMUM_PHASE_SEPARATION: f64 = 1e-6;
pub const COMPOSITION_ROOT_TOLERANCE: f64 = 1e-13;
pub const CRITICAL_FACTOR_GUARD: f64 = 1e-7;
const EDGE_MOLE_FRACTION: f64 = 1e-12;
const MAXIMUM_TIE_LINES: usize = 16;

#[derive(Clone, Debug, PartialEq)]
pub struct LleControls {
    pub screen_intervals: usize,
    pub max_root_iterations: usize,
    pub max_evaluations: usize,
    pub max_wall_seconds: f64,
}
impl Default for LleControls {
    fn default() -> Self {
        Self {
            screen_intervals: 512,
            max_root_iterations: 100,
            max_evaluations: 50_000,
            max_wall_seconds: 10.0,
        }
    }
}
fn error(code: &'static str, what: impl Into<String>) -> LiquidMixError {
    LiquidMixError {
        code,
        what: what.into(),
        fix: match code {
            "FCHEM-WK-BUDGET" => {
                "Reduce the phase-analysis work or use a larger bounded allowance within the shared job budget."
            }
            "FCHEM-IO-SCHEMA-INVALID" => {
                "Use finite bounded binary phase-analysis controls and the documented specification schema."
            }
            _ => {
                "Refine the composition screen or model inputs; use independent phase-equilibrium measurements before treating numerical results as material evidence."
            }
        },
    }
}
fn unresolved(what: impl Into<String>) -> LiquidMixError {
    error("FCHEM-PHASE-UNRESOLVED", what)
}

impl LleControls {
    pub fn validate(&self) -> Result<(), LiquidMixError> {
        if !(64..=4096).contains(&self.screen_intervals)
            || !(16..=256).contains(&self.max_root_iterations)
            || !(1..=1_000_000).contains(&self.max_evaluations)
            || !self.max_wall_seconds.is_finite()
            || self.max_wall_seconds <= 0.0
            || self.max_wall_seconds > 15.0
        {
            return Err(error(
                "FCHEM-IO-SCHEMA-INVALID",
                "LLE controls require 64..4096 screen intervals, 16..256 root iterations, 1..1000000 evaluations and 0 < wall seconds <= 15",
            ));
        }
        Ok(())
    }
    pub fn canonical_json(&self) -> String {
        object(&[
            (
                "protocol",
                json_escape("binary-owner-potential-common-tangent-finite-screen-v1"),
            ),
            ("screen_intervals", self.screen_intervals.to_string()),
            ("max_root_iterations", self.max_root_iterations.to_string()),
            ("max_evaluations", self.max_evaluations.to_string()),
            ("max_wall_seconds", number(self.max_wall_seconds)),
            (
                "grid",
                json_escape(
                    "union of uniform and log-odds grids plus pure endpoints; refine interval count by two",
                ),
            ),
            ("refinement_factor", "2".into()),
            ("edge_mole_fraction", number(EDGE_MOLE_FRACTION)),
            ("audit_tolerance_over_rt", number(LLE_AUDIT_TOLERANCE)),
            ("minimum_phase_separation", number(MINIMUM_PHASE_SEPARATION)),
            (
                "composition_root_tolerance",
                number(COMPOSITION_ROOT_TOLERANCE),
            ),
            ("critical_factor_guard", number(CRITICAL_FACTOR_GUARD)),
            ("maximum_tie_lines", MAXIMUM_TIE_LINES.to_string()),
        ])
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LlePhase {
    pub fraction_of_total_moles: f64,
    pub mole_fractions: [f64; 2],
    pub ln_gamma: [f64; 2],
    pub mixing_gibbs_over_rt: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct LleTieLine {
    pub lower_x: f64,
    pub upper_x: f64,
    pub chemical_potential_residual_over_rt: f64,
    pub common_tangent_residual_over_rt: f64,
    pub minimum_sampled_support_distance_over_rt: f64,
    pub endpoint_thermodynamic_factors: [f64; 2],
    pub iterations: usize,
    lower: BinaryLiquidPoint,
    upper: BinaryLiquidPoint,
}
#[derive(Clone, Debug, PartialEq)]
pub struct LleStats {
    pub evaluations: usize,
    pub primary_screen_points: usize,
    pub refined_screen_points: usize,
    pub primary_candidate_count: usize,
    pub refined_candidate_count: usize,
    pub maximum_screen_spacing: f64,
    pub root_iterations: usize,
}
#[derive(Clone, Debug, PartialEq)]
pub struct LleReport {
    pub species: Vec<String>,
    pub temperature_k: f64,
    pub feed_mole_fractions: [f64; 2],
    pub feed_classification: &'static str,
    pub phases: Vec<LlePhase>,
    pub tie_lines: Vec<LleTieLine>,
    pub spinodal_points: Vec<f64>,
    pub homogeneous_mixing_gibbs_over_rt: f64,
    pub equilibrium_mixing_gibbs_over_rt: f64,
    pub gibbs_change_over_rt: f64,
    pub material_balance_residual: f64,
    pub chemical_potential_residual_over_rt: Option<f64>,
    pub common_tangent_residual_over_rt: Option<f64>,
    pub minimum_sampled_support_distance_over_rt: Option<f64>,
    pub controls: LleControls,
    pub stats: LleStats,
}
impl LleReport {
    /// Finite numerical screening only. The point must come from the SAME
    /// canonical liquid model and temperature; no empirical authority is added.
    pub fn homogeneous_stability_at(&self, point: &BinaryLiquidPoint) -> &'static str {
        if point.x == 0.0 || point.x == 1.0 {
            return "pure_endpoint";
        }
        for tie in &self.tie_lines {
            if (point.x - tie.lower_x).abs() <= 8.0 * COMPOSITION_ROOT_TOLERANCE
                || (point.x - tie.upper_x).abs() <= 8.0 * COMPOSITION_ROOT_TOLERANCE
            {
                return "coexistence_endpoint";
            }
            if point.x > tie.lower_x && point.x < tie.upper_x {
                return "two_liquid_region";
            }
        }
        if point.thermodynamic_factor < -CRITICAL_FACTOR_GUARD {
            "locally_unstable"
        } else if point.thermodynamic_factor <= CRITICAL_FACTOR_GUARD {
            "near_critical_unresolved"
        } else {
            "finite_screen_homogeneous"
        }
    }
    pub fn homogeneous_allowed(&self, point: &BinaryLiquidPoint) -> bool {
        matches!(
            self.homogeneous_stability_at(point),
            "pure_endpoint" | "coexistence_endpoint" | "finite_screen_homogeneous"
        )
    }
}
struct Work<'a, C> {
    model: &'a BinaryLiquid,
    controls: &'a LleControls,
    cancelled: C,
    start: Instant,
    evaluations: usize,
    root_iterations: usize,
}
impl<C: FnMut() -> bool> Work<'_, C> {
    fn check(&mut self) -> Result<(), LiquidMixError> {
        if (self.cancelled)()
            || self.start.elapsed().as_secs_f64() >= self.controls.max_wall_seconds
        {
            return Err(error(
                "FCHEM-WK-BUDGET",
                "binary coexistence analysis was cancelled or reached its wall-time cap",
            ));
        }
        Ok(())
    }
    fn at(&mut self, x: f64) -> Result<BinaryLiquidPoint, LiquidMixError> {
        self.check()?;
        if self.evaluations >= self.controls.max_evaluations {
            return Err(error(
                "FCHEM-WK-BUDGET",
                "binary coexistence reached its potential-evaluation cap",
            ));
        }
        self.evaluations += 1;
        self.model.at(x)
    }
}
fn grid<C: FnMut() -> bool>(
    work: &mut Work<C>,
    intervals: usize,
) -> Result<Vec<BinaryLiquidPoint>, LiquidMixError> {
    let limit = ln((1.0 - EDGE_MOLE_FRACTION) / EDGE_MOLE_FRACTION);
    let mut values = Vec::with_capacity(2 * (intervals + 1));
    for i in 0..=intervals {
        work.check()?;
        values.push(i as f64 / intervals as f64);
        let u = limit * (2.0 * i as f64 / intervals as f64 - 1.0);
        values.push(if u < 0.0 {
            let e = exp(u);
            e / (1.0 + e)
        } else {
            1.0 / (1.0 + exp(-u))
        });
    }
    values.sort_by(f64::total_cmp);
    let mut unique: Vec<f64> = Vec::with_capacity(values.len());
    for value in values {
        // Near-duplicate union nodes have meaningless secant denominators.
        if unique
            .last()
            .is_none_or(|last| value - *last > 8.0 * f64::EPSILON)
            || value == 1.0
        {
            unique.push(value);
        }
    }
    unique.into_iter().map(|x| work.at(x)).collect()
}
fn secant(a: &BinaryLiquidPoint, b: &BinaryLiquidPoint) -> f64 {
    (b.g_mix_over_rt - a.g_mix_over_rt) / (b.x - a.x)
}
fn hull_gaps<C: FnMut() -> bool>(
    work: &mut Work<C>,
    points: &[BinaryLiquidPoint],
) -> Result<Vec<[usize; 2]>, LiquidMixError> {
    let mut hull: Vec<usize> = Vec::new();
    for index in 0..points.len() {
        work.check()?;
        while hull.len() >= 2 {
            let a = hull[hull.len() - 2];
            let b = hull[hull.len() - 1];
            if secant(&points[a], &points[b]) < secant(&points[b], &points[index]) {
                break;
            }
            hull.pop();
        }
        hull.push(index);
    }
    let mut gaps = Vec::new();
    for pair in hull.windows(2) {
        if pair[1] <= pair[0] + 1 {
            continue;
        }
        let left = &points[pair[0]];
        let right = &points[pair[1]];
        let slope = secant(left, right);
        let witness = points[pair[0] + 1..pair[1]]
            .iter()
            .map(|p| p.g_mix_over_rt - left.g_mix_over_rt - (p.x - left.x) * slope)
            .fold(0.0, f64::max);
        if witness <= LLE_AUDIT_TOLERANCE {
            continue;
        }
        if right.x - left.x <= MINIMUM_PHASE_SEPARATION {
            return Err(unresolved(
                "a nonconvexity witness has unresolved near-critical phase separation",
            ));
        }
        gaps.push([pair[0], pair[1]]);
    }
    if gaps.len() > MAXIMUM_TIE_LINES {
        return Err(unresolved(
            "too many distinct coexistence candidates for the declared phase cap",
        ));
    }
    Ok(gaps)
}
fn residuals(
    left: &BinaryLiquidPoint,
    right: &BinaryLiquidPoint,
) -> Result<([f64; 2], f64), LiquidMixError> {
    let Some((la, lb)) =
        left.chemical_potentials_over_rt[0].zip(left.chemical_potentials_over_rt[1])
    else {
        return Err(unresolved("a coexistence endpoint is numerically pure"));
    };
    let Some((ra, rb)) =
        right.chemical_potentials_over_rt[0].zip(right.chemical_potentials_over_rt[1])
    else {
        return Err(unresolved("a coexistence endpoint is numerically pure"));
    };
    let slope = secant(left, right);
    let tangent = (left.dg_dx_over_rt.unwrap() - slope)
        .abs()
        .max((right.dg_dx_over_rt.unwrap() - slope).abs());
    Ok(([la - ra, lb - rb], tangent))
}
fn norm(values: [f64; 2], tangent: f64) -> f64 {
    values[0].abs().max(values[1].abs()).max(tangent)
}
fn polish<C: FnMut() -> bool>(
    work: &mut Work<C>,
    seed_left: f64,
    seed_right: f64,
) -> Result<LleTieLine, LiquidMixError> {
    let mut left = work.at(seed_left.max(EDGE_MOLE_FRACTION))?;
    let mut right = work.at(seed_right.min(1.0 - EDGE_MOLE_FRACTION))?;
    for iteration in 0..=work.controls.max_root_iterations {
        work.check()?;
        let gap = right.x - left.x;
        if gap <= MINIMUM_PHASE_SEPARATION
            || left.thermodynamic_factor <= CRITICAL_FACTOR_GUARD
            || right.thermodynamic_factor <= CRITICAL_FACTOR_GUARD
        {
            return Err(unresolved(
                "coexistence candidate is trivial, locally unstable or too near criticality",
            ));
        }
        let (f, tangent) = residuals(&left, &right)?;
        let residual = norm(f, tangent);
        if residual <= LLE_AUDIT_TOLERANCE {
            let a = work.at(left.x)?;
            let b = work.at(right.x)?;
            let (fresh, tangent) = residuals(&a, &b)?;
            if norm(fresh, tangent) > LLE_AUDIT_TOLERANCE {
                return Err(error(
                    "FCHEM-NUM-BALANCE",
                    "fresh endpoint evaluations do not close chemical equilibrium",
                ));
            }
            return Ok(LleTieLine {
                lower_x: a.x,
                upper_x: b.x,
                chemical_potential_residual_over_rt: fresh[0].abs().max(fresh[1].abs()),
                common_tangent_residual_over_rt: tangent,
                minimum_sampled_support_distance_over_rt: 0.0,
                endpoint_thermodynamic_factors: [a.thermodynamic_factor, b.thermodynamic_factor],
                iterations: iteration,
                lower: a,
                upper: b,
            });
        }
        if iteration == work.controls.max_root_iterations {
            break;
        }
        work.root_iterations += 1;
        let kl = left.d2g_dx2_over_rt.unwrap();
        let kr = right.d2g_dx2_over_rt.unwrap();
        // Jacobian of both component chemical-potential equalities. Its
        // determinant kl*kr*(x_right-x_left) excludes the trivial equal phase.
        let dl = -(right.x * f[0] + (1.0 - right.x) * f[1]) / (kl * gap);
        let dr = -(left.x * f[0] + (1.0 - left.x) * f[1]) / (kr * gap);
        if !dl.is_finite() || !dr.is_finite() {
            return Err(unresolved("coexistence Jacobian is unresolved"));
        }
        let mut damping = 1.0;
        let mut next = None;
        for _ in 0..40 {
            work.check()?;
            let a = left.x + damping * dl;
            let b = right.x + damping * dr;
            if a >= EDGE_MOLE_FRACTION
                && b <= 1.0 - EDGE_MOLE_FRACTION
                && b - a > MINIMUM_PHASE_SEPARATION
            {
                let pa = work.at(a)?;
                let pb = work.at(b)?;
                if pa.thermodynamic_factor > CRITICAL_FACTOR_GUARD
                    && pb.thermodynamic_factor > CRITICAL_FACTOR_GUARD
                {
                    let (trial, t) = residuals(&pa, &pb)?;
                    if norm(trial, t) < residual {
                        next = Some((pa, pb));
                        break;
                    }
                }
            }
            damping *= 0.5;
        }
        let Some((a, b)) = next else {
            return Err(unresolved(
                "common-tangent polishing stalled at the declared numerical resolution",
            ));
        };
        left = a;
        right = b;
    }
    Err(unresolved(
        "common-tangent polishing exhausted its bounded iteration count",
    ))
}
fn spinodals<C: FnMut() -> bool>(
    work: &mut Work<C>,
    points: &[BinaryLiquidPoint],
) -> Result<Vec<f64>, LiquidMixError> {
    let mut roots = Vec::new();
    for pair in points.windows(2) {
        work.check()?;
        let (mut a, mut b) = (pair[0].x, pair[1].x);
        let mut fa = pair[0].thermodynamic_factor;
        let fb = pair[1].thermodynamic_factor;
        if fa == 0.0 {
            roots.push(a);
            continue;
        }
        if fb == 0.0 {
            roots.push(b);
            continue;
        }
        if fa.is_sign_positive() == fb.is_sign_positive() {
            continue;
        }
        let mut resolved = false;
        for _ in 0..work.controls.max_root_iterations {
            work.root_iterations += 1;
            let midpoint = a + (b - a) * 0.5;
            let fm = work.at(midpoint)?.thermodynamic_factor;
            if fm == 0.0 || b - a <= COMPOSITION_ROOT_TOLERANCE {
                roots.push(midpoint);
                resolved = true;
                break;
            }
            if fm.is_sign_positive() == fa.is_sign_positive() {
                a = midpoint;
                fa = fm;
            } else {
                b = midpoint;
            }
        }
        if !resolved {
            return Err(unresolved(
                "sampled spinodal crossing exceeded its root budget",
            ));
        }
    }
    roots.sort_by(f64::total_cmp);
    roots.dedup_by(|a, b| (*a - *b).abs() <= 8.0 * COMPOSITION_ROOT_TOLERANCE);
    Ok(roots)
}
fn phase(point: &BinaryLiquidPoint, fraction: f64) -> LlePhase {
    LlePhase {
        fraction_of_total_moles: fraction,
        mole_fractions: [point.x, 1.0 - point.x],
        ln_gamma: point.ln_gamma,
        mixing_gibbs_over_rt: point.g_mix_over_rt,
    }
}
pub fn evaluate(
    spec: &LiquidMixSpec,
    controls: &LleControls,
    cancelled: impl FnMut() -> bool,
) -> Result<LleReport, LiquidMixError> {
    let model = BinaryLiquid::new(spec)?;
    screen(&model, controls, cancelled)
}
/// Screen the whole binary composition interval at fixed T, including when
/// the declared feed is pure or lies outside a discovered miscibility gap.
pub fn screen<C: FnMut() -> bool>(
    model: &BinaryLiquid,
    controls: &LleControls,
    cancelled: C,
) -> Result<LleReport, LiquidMixError> {
    controls.validate()?;
    let mut work = Work {
        model,
        controls,
        cancelled,
        start: Instant::now(),
        evaluations: 0,
        root_iterations: 0,
    };
    work.check()?;
    let primary = grid(&mut work, controls.screen_intervals)?;
    let primary_gaps = hull_gaps(&mut work, &primary)?;
    let refined = grid(&mut work, 2 * controls.screen_intervals)?;
    let gaps = hull_gaps(&mut work, &refined)?;
    let minimum_factor = refined
        .iter()
        .map(|p| p.thermodynamic_factor)
        .fold(f64::INFINITY, f64::min);
    if gaps.is_empty() && minimum_factor <= CRITICAL_FACTOR_GUARD {
        return Err(unresolved(
            "sampled negative or marginal curvature has no resolved nontrivial coexistence chord",
        ));
    }
    let mut tie_lines = Vec::with_capacity(gaps.len());
    for [a, b] in &gaps {
        tie_lines.push(polish(&mut work, refined[*a].x, refined[*b].x)?);
    }
    tie_lines.sort_by(|a, b| a.lower_x.total_cmp(&b.lower_x));
    if tie_lines
        .windows(2)
        .any(|p| p[0].upper_x >= p[1].lower_x - MINIMUM_PHASE_SEPARATION)
    {
        return Err(unresolved(
            "candidate tie lines overlap or leave an unresolved intermediate phase",
        ));
    }
    if refined.iter().any(|p| {
        p.thermodynamic_factor < -CRITICAL_FACTOR_GUARD
            && !tie_lines
                .iter()
                .any(|t| p.x >= t.lower_x && p.x <= t.upper_x)
    }) {
        return Err(unresolved(
            "a sampled spinodal interval is outside every resolved coexistence gap",
        ));
    }
    let spinodal_points = spinodals(&mut work, &refined)?;
    let feed = work.at(model.spec.mole_fractions[0])?;
    let selected = tie_lines
        .iter()
        .position(|t| feed.x > t.lower_x && feed.x < t.upper_x);
    let mut minimum_support = None::<f64>;
    // Fresh owner evaluations test every refined grid composition against the
    // polished tangent. Initial zero is the exactly represented lower endpoint.
    for tie in &mut tie_lines {
        let slope = secant(&tie.lower, &tie.upper);
        let mut minimum = 0.0_f64;
        for sample in &refined {
            let p = work.at(sample.x)?;
            minimum = minimum
                .min(p.g_mix_over_rt - tie.lower.g_mix_over_rt - (p.x - tie.lower_x) * slope);
        }
        if minimum < -LLE_AUDIT_TOLERANCE {
            return Err(unresolved(
                "a polished common tangent lies above another sampled liquid state",
            ));
        }
        tie.minimum_sampled_support_distance_over_rt = minimum;
        minimum_support = Some(minimum_support.map_or(minimum, |v| v.min(minimum)));
    }
    let (phases, classification, chemical, tangent) = if let Some(index) = selected {
        let tie = &tie_lines[index];
        let upper_fraction = (feed.x - tie.lower_x) / (tie.upper_x - tie.lower_x);
        if !upper_fraction.is_finite() || !(0.0..=1.0).contains(&upper_fraction) {
            return Err(error(
                "FCHEM-NUM-BALANCE",
                "liquid lever-rule fractions cannot be represented",
            ));
        }
        let class = if feed.thermodynamic_factor < -CRITICAL_FACTOR_GUARD {
            "spinodal_feed"
        } else if feed.thermodynamic_factor <= CRITICAL_FACTOR_GUARD {
            "spinodal_boundary_feed"
        } else {
            "metastable_feed"
        };
        (
            vec![
                phase(&tie.lower, 1.0 - upper_fraction),
                phase(&tie.upper, upper_fraction),
            ],
            class,
            Some(tie.chemical_potential_residual_over_rt),
            Some(tie.common_tangent_residual_over_rt),
        )
    } else {
        let class = if feed.x == 0.0 || feed.x == 1.0 {
            "pure_endpoint"
        } else if tie_lines.iter().any(|t| {
            (feed.x - t.lower_x).abs() <= 8.0 * COMPOSITION_ROOT_TOLERANCE
                || (feed.x - t.upper_x).abs() <= 8.0 * COMPOSITION_ROOT_TOLERANCE
        }) {
            "coexistence_endpoint"
        } else if feed.thermodynamic_factor <= CRITICAL_FACTOR_GUARD {
            return Err(unresolved(
                "feed is unstable or marginal outside the resolved coexistence gaps",
            ));
        } else {
            "finite_screen_homogeneous"
        };
        if let Some(slope) = feed.dg_dx_over_rt {
            let mut minimum = 0.0_f64;
            for sample in &refined {
                let p = work.at(sample.x)?;
                minimum =
                    minimum.min(p.g_mix_over_rt - feed.g_mix_over_rt - (p.x - feed.x) * slope);
            }
            if minimum < -LLE_AUDIT_TOLERANCE {
                return Err(unresolved(
                    "feed tangent has a sampled instability witness outside the resolved tie lines",
                ));
            }
            minimum_support = Some(minimum_support.map_or(minimum, |v| v.min(minimum)));
        }
        (vec![phase(&feed, 1.0)], class, None, None)
    };
    let mut recovered = [0.0, 0.0];
    for p in &phases {
        for (r, x) in recovered.iter_mut().zip(p.mole_fractions) {
            *r += p.fraction_of_total_moles * x;
        }
    }
    let material_balance_residual = (recovered[0] - feed.x)
        .abs()
        .max((recovered[1] - (1.0 - feed.x)).abs());
    let equilibrium_mixing_gibbs_over_rt = phases
        .iter()
        .map(|p| p.fraction_of_total_moles * p.mixing_gibbs_over_rt)
        .sum::<f64>();
    let gibbs_change_over_rt = equilibrium_mixing_gibbs_over_rt - feed.g_mix_over_rt;
    if !equilibrium_mixing_gibbs_over_rt.is_finite()
        || !gibbs_change_over_rt.is_finite()
        || material_balance_residual > LLE_AUDIT_TOLERANCE
        || gibbs_change_over_rt > LLE_AUDIT_TOLERANCE
    {
        return Err(error(
            "FCHEM-NUM-BALANCE",
            "liquid fractions or mixing-Gibbs reduction do not close",
        ));
    }
    work.check()?;
    Ok(LleReport {
        species: model.spec.species.clone(),
        temperature_k: model.spec.temperature_k,
        feed_mole_fractions: [feed.x, 1.0 - feed.x],
        feed_classification: classification,
        phases,
        tie_lines,
        spinodal_points,
        homogeneous_mixing_gibbs_over_rt: feed.g_mix_over_rt,
        equilibrium_mixing_gibbs_over_rt,
        gibbs_change_over_rt,
        material_balance_residual,
        chemical_potential_residual_over_rt: chemical,
        common_tangent_residual_over_rt: tangent,
        minimum_sampled_support_distance_over_rt: minimum_support,
        controls: controls.clone(),
        stats: LleStats {
            evaluations: work.evaluations,
            primary_screen_points: primary.len(),
            refined_screen_points: refined.len(),
            primary_candidate_count: primary_gaps.len(),
            refined_candidate_count: gaps.len(),
            maximum_screen_spacing: refined
                .windows(2)
                .map(|p| p[1].x - p[0].x)
                .fold(0.0, f64::max),
            root_iterations: work.root_iterations,
        },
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
fn object(fields: &[(&str, String)]) -> String {
    format!(
        "{{{}}}",
        fields
            .iter()
            .map(|(k, v)| format!("{}:{v}", json_escape(k)))
            .collect::<Vec<_>>()
            .join(",")
    )
}
impl LleReport {
    pub fn to_json(&self) -> String {
        let phases = self
            .phases
            .iter()
            .map(|p| {
                object(&[
                    ("fraction_of_total_moles", number(p.fraction_of_total_moles)),
                    ("mole_fractions", numbers(&p.mole_fractions)),
                    ("ln_gamma", numbers(&p.ln_gamma)),
                    ("mixing_gibbs_over_rt", number(p.mixing_gibbs_over_rt)),
                ])
            })
            .collect::<Vec<_>>()
            .join(",");
        let ties = self
            .tie_lines
            .iter()
            .map(|t| {
                object(&[
                    ("lower_x", number(t.lower_x)),
                    ("upper_x", number(t.upper_x)),
                    ("lower_ln_gamma", numbers(&t.lower.ln_gamma)),
                    ("upper_ln_gamma", numbers(&t.upper.ln_gamma)),
                    (
                        "chemical_potential_residual_over_rt",
                        number(t.chemical_potential_residual_over_rt),
                    ),
                    (
                        "common_tangent_residual_over_rt",
                        number(t.common_tangent_residual_over_rt),
                    ),
                    (
                        "minimum_sampled_support_distance_over_rt",
                        number(t.minimum_sampled_support_distance_over_rt),
                    ),
                    (
                        "endpoint_thermodynamic_factors",
                        numbers(&t.endpoint_thermodynamic_factors),
                    ),
                    ("iterations", t.iterations.to_string()),
                ])
            })
            .collect::<Vec<_>>()
            .join(",");
        object(&[
            ("schema", json_escape("fchem.binary-lle.v1")),
            ("claim_class", json_escape("Estimated")),
            ("admitted", "false".into()),
            (
                "species",
                format!(
                    "[{}]",
                    self.species
                        .iter()
                        .map(|s| json_escape(s))
                        .collect::<Vec<_>>()
                        .join(",")
                ),
            ),
            ("temperature_k", number(self.temperature_k)),
            (
                "composition_coordinate",
                json_escape("mole fraction of first canonical species"),
            ),
            ("feed_mole_fractions", numbers(&self.feed_mole_fractions)),
            ("feed_classification", json_escape(self.feed_classification)),
            ("phases", format!("[{phases}]")),
            ("tie_lines", format!("[{ties}]")),
            ("spinodal_points", numbers(&self.spinodal_points)),
            (
                "homogeneous_mixing_gibbs_over_rt",
                number(self.homogeneous_mixing_gibbs_over_rt),
            ),
            (
                "equilibrium_mixing_gibbs_over_rt",
                number(self.equilibrium_mixing_gibbs_over_rt),
            ),
            ("gibbs_change_over_rt", number(self.gibbs_change_over_rt)),
            (
                "material_balance_residual",
                number(self.material_balance_residual),
            ),
            (
                "chemical_potential_residual_over_rt",
                optional(self.chemical_potential_residual_over_rt),
            ),
            (
                "common_tangent_residual_over_rt",
                optional(self.common_tangent_residual_over_rt),
            ),
            (
                "minimum_sampled_support_distance_over_rt",
                optional(self.minimum_sampled_support_distance_over_rt),
            ),
            ("controls", self.controls.canonical_json()),
            (
                "stats",
                object(&[
                    ("evaluations", self.stats.evaluations.to_string()),
                    (
                        "primary_screen_points",
                        self.stats.primary_screen_points.to_string(),
                    ),
                    (
                        "refined_screen_points",
                        self.stats.refined_screen_points.to_string(),
                    ),
                    (
                        "primary_candidate_count",
                        self.stats.primary_candidate_count.to_string(),
                    ),
                    (
                        "refined_candidate_count",
                        self.stats.refined_candidate_count.to_string(),
                    ),
                    (
                        "maximum_screen_spacing",
                        number(self.stats.maximum_screen_spacing),
                    ),
                    ("root_iterations", self.stats.root_iterations.to_string()),
                ]),
            ),
            (
                "scope",
                json_escape(
                    "binary equal-pressure non-electrolyte small-molecule liquids; fixed temperature; unchanged pinned excess-Gibbs laws; no polymer network, electrolyte, kinetics or pressure law",
                ),
            ),
            (
                "stability_evidence",
                json_escape(
                    "finite uniform/log-odds convex-envelope seeds, root-polished chemical equality and fresh finite tangent-support audit; no global-minimum certificate; unresolved narrow or unsampled features can remain",
                ),
            ),
            (
                "spinodal_interpretation",
                json_escape(
                    "zero homogeneous thermodynamic curvature; negative curvature is an instability, not a negative molecular diffusivity",
                ),
            ),
        ])
    }
}

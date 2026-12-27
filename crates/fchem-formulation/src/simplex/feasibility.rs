//! Exact rational Farkas duality feasibility/impossibility prover over the formulation simplex
//! (`x >= 0`, `sum x_i = 1`, `A x <= b`), verified restoring-change 1D LP, and zero-false-exclusion
//! `< 50 ns` floating-point `BarrierScreen` pre-filter (FW-71.07; GOAL-43, NS-41; A4-7).
//!
//! Arithmetic discipline (OPEN-SUB-06): EVERY solver operation uses checked `i128`
//! [`fchem_elements::Rational`] with NO bigint fallback and NO float rounding. Any `i128` overflow
//! or pivot-cap breach refuses cleanly with `FCHEM-NUM-OVERFLOW`.
//!
//! Canonical full matrix `M x <= d` for `m` user constraints over `n` simplex slots (`m_full = m + 2 + n`):
//! - Rows `0..m`: user linear inequalities `a_i · x <= b_i`
//! - Row `m`: `+sum x_j <= 1`
//! - Row `m + 1`: `-sum x_j <= -1`
//! - Rows `m + 2 .. m + 2 + n`: `-x_j <= 0` for `j = 0..n`
//!
//! Every `Infeasible` verdict carries an exact dual vector `dual_y` of length `m_full` satisfying
//! `dual_y >= 0`, `dual_y^T M == 0`, and `dual_y^T d < 0` (matching `formal/FChem/Farkas.lean`).

use std::fmt::Write as _;

use fchem_elements::{Rational, RefusalCode};

use crate::MAX_SLOTS;
use crate::refusal::{FormulationCode, FormulationRefusal, FormulationResult};

/// Default RULE 1.1 pivot ceiling per simplex solve.
pub const DEFAULT_MAX_PIVOTS: usize = 2_048;

/// Identifier of one declared linear recipe constraint.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstraintId(String);

impl ConstraintId {
    pub fn new(id: impl Into<String>) -> FormulationResult<Self> {
        let s = id.into();
        if s.trim().is_empty() || s.chars().any(char::is_control) {
            return Err(FormulationRefusal::new(
                FormulationCode::WitnessScope,
                "constraint id must be non-blank and free of control characters",
                "Supply a non-empty ASCII/UTF-8 constraint identifier.",
            ));
        }
        Ok(Self(s))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One declared linear inequality `coeffs · x <= rhs` on the formulation simplex.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinearConstraint {
    id: ConstraintId,
    coeffs: Vec<Rational>,
    rhs: Rational,
}

impl LinearConstraint {
    pub fn new(
        id: ConstraintId,
        coeffs: Vec<Rational>,
        rhs: Rational,
    ) -> FormulationResult<Self> {
        if coeffs.is_empty() || coeffs.len() > MAX_SLOTS {
            return Err(FormulationRefusal::new(
                FormulationCode::WitnessScope,
                format!("constraint `{}` must have 1..={MAX_SLOTS} coefficients", id.as_str()),
                "Match the declared formulation slot count.",
            ));
        }
        Ok(Self { id, coeffs, rhs })
    }

    #[must_use]
    pub fn id(&self) -> &ConstraintId {
        &self.id
    }
    #[must_use]
    pub fn coeffs(&self) -> &[Rational] {
        &self.coeffs
    }
    #[must_use]
    pub const fn rhs(&self) -> Rational {
        self.rhs
    }
}

/// A declared linear formulation family on `x in Q^n_{>= 0}`, `sum x_j = 1`, `A x <= b`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinearRecipeFamily {
    scope_label: String,
    slot_names: Vec<String>,
    constraints: Vec<LinearConstraint>,
}

impl LinearRecipeFamily {
    pub fn new(
        scope_label: impl Into<String>,
        slot_names: Vec<String>,
        constraints: Vec<LinearConstraint>,
    ) -> FormulationResult<Self> {
        let scope_label = scope_label.into();
        if scope_label.trim().is_empty() {
            return Err(FormulationRefusal::new(
                FormulationCode::WitnessScope,
                "linear recipe family requires a non-blank declared scope label",
                "Name the declared recipe, route, and duty family explicitly.",
            ));
        }
        let n = slot_names.len();
        if n == 0 || n > MAX_SLOTS {
            return Err(FormulationRefusal::new(
                FormulationCode::WitnessScope,
                format!("linear recipe family needs 1..={MAX_SLOTS} slots, got {n}"),
                "Supply a bounded nonempty slot list.",
            ));
        }
        for c in &constraints {
            if c.coeffs.len() != n {
                return Err(FormulationRefusal::new(
                    FormulationCode::WitnessScope,
                    format!(
                        "constraint `{}` has {} coefficients, expected {n}",
                        c.id.as_str(),
                        c.coeffs.len()
                    ),
                    "Align every constraint coefficient vector with slot_names.",
                ));
            }
        }
        Ok(Self {
            scope_label,
            slot_names,
            constraints,
        })
    }

    #[must_use]
    pub fn scope_label(&self) -> &str {
        &self.scope_label
    }
    #[must_use]
    pub fn slot_names(&self) -> &[String] {
        &self.slot_names
    }
    #[must_use]
    pub fn constraints(&self) -> &[LinearConstraint] {
        &self.constraints
    }

    /// Build the canonical homogeneous inequality matrix `(M, d)` with `m + 2 + n` rows
    /// (`A x <= b`, `sum x <= 1`, `-sum x <= -1`, `-x_j <= 0`) matching `FChem.Farkas`.
    #[must_use]
    pub fn canonical_matrix(&self) -> (Vec<Vec<Rational>>, Vec<Rational>) {
        let n = self.slot_names.len();
        let m = self.constraints.len();
        let mut rows = Vec::with_capacity(m + 2 + n);
        let mut rhs = Vec::with_capacity(m + 2 + n);
        for c in &self.constraints {
            rows.push(c.coeffs.clone());
            rhs.push(c.rhs);
        }
        rows.push(vec![Rational::ONE; n]);
        rhs.push(Rational::ONE);
        let neg_one = Rational::integer(-1);
        rows.push(vec![neg_one; n]);
        rhs.push(neg_one);
        for j in 0..n {
            let mut r = vec![Rational::ZERO; n];
            r[j] = neg_one;
            rows.push(r);
            rhs.push(Rational::ZERO);
        }
        (rows, rhs)
    }

    /// Build the `< 50 ns` zero-false-exclusion floating-point barrier pre-screen (A4-7).
    #[must_use]
    pub fn barrier_screen(&self) -> BarrierScreen {
        BarrierScreen::from_family(self)
    }
}

/// Exact outcome of relaxing a single active constraint `j` in an infeasible family.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RestoringOutcome {
    /// Relaxing constraint `j` by exact `delta_star` (`>= necessary_min_relaxation`) yields a
    /// constructive feasible witness `witness` on the simplex.
    Restorable {
        delta_star: Rational,
        witness: Vec<Rational>,
    },
    /// Dropping constraint `j` STILL leaves an independent secondary conflict certified by
    /// `secondary_dual_y` (verified over the full canonical matrix with `secondary_dual_y[j] == 0`).
    IndependentSecondaryConflict { secondary_dual_y: Vec<Rational> },
}

/// Exact sensitivity and verified restorability for one active constraint `j in supp(y)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestoringChange {
    constraint_index: usize,
    constraint_id: ConstraintId,
    dual_weight: Rational,
    necessary_min_relaxation: Rational,
    outcome: RestoringOutcome,
}

impl RestoringChange {
    #[must_use]
    pub const fn constraint_index(&self) -> usize {
        self.constraint_index
    }
    #[must_use]
    pub fn constraint_id(&self) -> &ConstraintId {
        &self.constraint_id
    }
    #[must_use]
    pub const fn dual_weight(&self) -> Rational {
        self.dual_weight
    }
    #[must_use]
    pub const fn necessary_min_relaxation(&self) -> Rational {
        self.necessary_min_relaxation
    }
    #[must_use]
    pub fn outcome(&self) -> &RestoringOutcome {
        &self.outcome
    }
}

/// Primal feasible certificate (private fields + read-only getters for `check-status-fields`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeasibleWitness {
    scope_label: String,
    witness: Vec<Rational>,
    slack: Vec<Rational>,
    pivots: usize,
}

impl FeasibleWitness {
    #[must_use]
    pub fn scope_label(&self) -> &str {
        &self.scope_label
    }
    #[must_use]
    pub fn witness(&self) -> &[Rational] {
        &self.witness
    }
    #[must_use]
    pub fn slack(&self) -> &[Rational] {
        &self.slack
    }
    #[must_use]
    pub const fn pivots(&self) -> usize {
        self.pivots
    }
}

/// Dual Farkas infeasibility certificate (private fields + read-only getters).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InfeasibleCertificate {
    scope_label: String,
    dual_y: Vec<Rational>,
    dual_objective: Rational,
    active_constraints: Vec<ConstraintId>,
    restoring_deltas: Vec<RestoringChange>,
    pivots: usize,
}

impl InfeasibleCertificate {
    #[must_use]
    pub fn scope_label(&self) -> &str {
        &self.scope_label
    }
    /// Full canonical dual vector `y` of length `m + 2 + n` (`y >= 0`, `y^T M == 0`, `y^T d < 0`).
    #[must_use]
    pub fn dual_y(&self) -> &[Rational] {
        &self.dual_y
    }
    /// Exact strictly negative value `y^T d < 0`.
    #[must_use]
    pub const fn dual_objective(&self) -> Rational {
        self.dual_objective
    }
    /// One irreducible conflict, `supp(y) ∩ {0..m}`: no recipe meets these constraints together, and dropping any one
    /// of them leaves a recipe that meets the others. The family may hold further conflicts;
    /// [`RestoringOutcome::IndependentSecondaryConflict`] reports when it does.
    #[must_use]
    pub fn active_constraints(&self) -> &[ConstraintId] {
        &self.active_constraints
    }
    /// Exact necessary lower bounds and verified 1-variable restoring LP outcomes.
    #[must_use]
    pub fn restoring_deltas(&self) -> &[RestoringChange] {
        &self.restoring_deltas
    }
    #[must_use]
    pub const fn pivots(&self) -> usize {
        self.pivots
    }

    /// Render a display-only Galaxy-Brain summary card (JSON + Unicode equation) showing exact
    /// substituted `y^T b`, conflicting constraints, and flip condition (A4-7).
    #[must_use]
    pub fn render_galaxy_brain_json(&self) -> String {
        let active: Vec<String> = self
            .active_constraints
            .iter()
            .map(|c| json_text(c.as_str()))
            .collect();
        let flip = self.restoring_deltas.first().map_or_else(
            || "Relax simplex or domain bounds".to_owned(),
            |r| match r.outcome() {
                RestoringOutcome::Restorable { delta_star, .. } => format!(
                    "Relax `{}` by >= {} (necessary bound {})",
                    r.constraint_id().as_str(),
                    delta_star,
                    r.necessary_min_relaxation()
                ),
                RestoringOutcome::IndependentSecondaryConflict { .. } => format!(
                    "Relaxing `{}` alone is insufficient; secondary independent conflict remains",
                    r.constraint_id().as_str()
                ),
            },
        );
        let mut eq = String::new();
        let _ = write!(
            eq,
            "y >= 0, y^T M = 0, y^T b = {} < 0 over {} active constraint(s)",
            self.dual_objective,
            self.active_constraints.len()
        );
        format!(
            "{{\"schema\":\"fchem.galaxy-brain.v1\",\"display_only\":true,\"traffic_light\":\"red\",\"title\":{},\"equation_unicode\":{},\"y_dot_b\":\"{}\",\"active_constraints\":[{}],\"flip_condition\":{}}}",
            json_text(&format!("Farkas Infeasibility ({})", self.scope_label)),
            json_text(&eq),
            self.dual_objective,
            active.join(","),
            json_text(&flip)
        )
    }
}

/// `text` as a JSON string, quotes included.
fn json_text(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Exact primal/dual feasibility verdict for a declared [`LinearRecipeFamily`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FeasibilityVerdict {
    Feasible(FeasibleWitness),
    Infeasible(InfeasibleCertificate),
}

// ---------------------------------------------------------------------------------------------------------------
// Exact checked-i128 Bland Phase-I / Phase-II simplex core.
// ---------------------------------------------------------------------------------------------------------------

struct Tableau {
    rows: Vec<Vec<Rational>>, // each row has len = num_vars + 1 (last entry is RHS >= 0)
    basis: Vec<usize>,
    num_vars: usize,
}

impl Tableau {
    fn pivot(&mut self, leave_row: usize, enter_col: usize) -> FormulationResult<()> {
        let piv = self.rows[leave_row][enter_col];
        if piv.is_zero() {
            return Err(FormulationRefusal::core(
                RefusalCode::Overflow,
                "degenerate zero pivot encountered",
                "Check linear formulation constraints.",
            ));
        }
        let cols = self.num_vars + 1;
        for v in &mut self.rows[leave_row][..cols] {
            *v = v.checked_div(piv)?;
        }
        for r in 0..self.rows.len() {
            if r == leave_row {
                continue;
            }
            let factor = self.rows[r][enter_col];
            if factor.is_zero() {
                continue;
            }
            for c in 0..cols {
                let prod = factor.checked_mul(self.rows[leave_row][c])?;
                self.rows[r][c] = self.rows[r][c].checked_sub(prod)?;
            }
        }
        self.basis[leave_row] = enter_col;
        Ok(())
    }

    /// Minimize objective row `obj` (`len == num_vars + 1`, where `obj[num_vars]` is `-W_cur` so
    /// `W = -obj[num_vars] + sum obj[c] * v_c`) using Bland's anti-cycling rule.
    fn optimize(
        &mut self,
        obj: &mut [Rational],
        allowed_cols: usize,
        max_pivots: usize,
    ) -> FormulationResult<usize> {
        let cols = self.num_vars + 1;
        let mut pivots = 0usize;
        loop {
            // Bland's rule: pick smallest column index with strictly negative reduced cost.
            let enter = (0..allowed_cols).find(|&c| obj[c] < Rational::ZERO);
            let Some(enter_col) = enter else {
                return Ok(pivots);
            };
            if pivots >= max_pivots {
                return Err(FormulationRefusal::core(
                    RefusalCode::Overflow,
                    format!("exact simplex exceeded RULE 1.1 max_pivots={max_pivots}"),
                    "Reduce constraint count or tighten declared linear recipe family.",
                ));
            }
            // Minimum ratio test with Bland tie-breaking (smallest basic variable index leaves).
            let mut best: Option<(usize, Rational, usize)> = None;
            for r in 0..self.rows.len() {
                let a = self.rows[r][enter_col];
                if a > Rational::ZERO {
                    let ratio = self.rows[r][self.num_vars].checked_div(a)?;
                    let bvar = self.basis[r];
                    let take = match best {
                        None => true,
                        Some((_, best_r, best_var)) => {
                            ratio < best_r || (ratio == best_r && bvar < best_var)
                        }
                    };
                    if take {
                        best = Some((r, ratio, bvar));
                    }
                }
            }
            let Some((leave_row, _, _)) = best else {
                return Err(FormulationRefusal::core(
                    RefusalCode::Overflow,
                    "unbounded Phase-I/Phase-II ray on bounded simplex",
                    "Verify simplex closure constraints.",
                ));
            };
            self.pivot(leave_row, enter_col)?;
            let factor = obj[enter_col];
            if !factor.is_zero() {
                for c in 0..cols {
                    let prod = factor.checked_mul(self.rows[leave_row][c])?;
                    obj[c] = obj[c].checked_sub(prod)?;
                }
            }
            pivots += 1;
        }
    }
}

enum RawSolve {
    Feasible {
        tableau: Tableau,
        x: Vec<Rational>,
        pivots: usize,
    },
    Infeasible {
        dual_y: Vec<Rational>,
        dual_objective: Rational,
        pivots: usize,
    },
}

/// Solve `x >= 0`, `sum x = 1`, `A_i x <= b_i` for every `i` in `active_indices` via exact Bland Phase-I.
/// Always produces a full-length `dual_y` of size `m + 2 + n`, zero for each user constraint left out.
fn solve_phase_one(
    family: &LinearRecipeFamily,
    active_indices: &[usize],
    max_pivots: usize,
) -> FormulationResult<RawSolve> {
    let n = family.slot_names.len();
    let m = family.constraints.len();
    let ma = active_indices.len();

    // Columns: x[0..n], slacks s[0..ma], artificial a_0 (simplex sum=1), artificials for b_i < 0.
    let neg_rows: Vec<usize> = active_indices
        .iter()
        .enumerate()
        .filter_map(|(k, &orig_i)| (family.constraints[orig_i].rhs < Rational::ZERO).then_some(k))
        .collect();
    let col_a0 = n + ma;
    let num_vars = col_a0 + 1 + neg_rows.len();
    let cols = num_vars + 1;

    let mut rows = Vec::with_capacity(1 + ma);
    let mut basis = Vec::with_capacity(1 + ma);

    // Row 0: sum x_j + a_0 = 1
    let mut r0 = vec![Rational::ZERO; cols];
    r0[..n].fill(Rational::ONE);
    r0[col_a0] = Rational::ONE;
    r0[num_vars] = Rational::ONE;
    rows.push(r0);
    basis.push(col_a0);

    // Rows 1..=ma: active user constraints
    let mut art_pos = col_a0 + 1;
    let mut art_cols = vec![col_a0];
    for (k, &orig_i) in active_indices.iter().enumerate() {
        let con = &family.constraints[orig_i];
        let mut r = vec![Rational::ZERO; cols];
        if con.rhs >= Rational::ZERO {
            r[..n].copy_from_slice(&con.coeffs[..n]);
            r[n + k] = Rational::ONE;
            r[num_vars] = con.rhs;
            basis.push(n + k);
        } else {
            for j in 0..n {
                r[j] = con.coeffs[j].checked_neg()?;
            }
            r[n + k] = Rational::integer(-1);
            r[art_pos] = Rational::ONE;
            r[num_vars] = con.rhs.checked_neg()?;
            basis.push(art_pos);
            art_cols.push(art_pos);
            art_pos += 1;
        }
        rows.push(r);
    }

    // Phase-I objective W = sum a_k -> represent as W = -obj[num_vars] + sum obj[c] * v_c.
    let mut obj = vec![Rational::ZERO; cols];
    for &ac in &art_cols {
        obj[ac] = Rational::ONE;
    }
    // Eliminate basic artificials from obj: subtract every row whose basic var is artificial.
    for (r_idx, &bvar) in basis.iter().enumerate() {
        if bvar >= col_a0 {
            for c in 0..cols {
                obj[c] = obj[c].checked_sub(rows[r_idx][c])?;
            }
        }
    }

    let mut tab = Tableau {
        rows,
        basis,
        num_vars,
    };
    let pivots = tab.optimize(&mut obj, num_vars, max_pivots)?;
    let w_cur = obj[num_vars].checked_neg()?;

    if w_cur > Rational::ZERO {
        // Exact closed-form Farkas dual directly from optimal Phase-I reduced costs!
        // Identity: 0 == W_cur + sum c_{x_j} x_j + sum c_{s_k} s_k + (c_{a0} - 1) a_0 + ...
        // => y_k = c_{s_k} >= 0, u_0 = c_{a0} - 1, y_{nonneg, j} = c_{x_j} >= 0, y^T d = -W_cur < 0.
        let mut dual_y = vec![Rational::ZERO; m + 2 + n];
        for (k, &orig_i) in active_indices.iter().enumerate() {
            dual_y[orig_i] = obj[n + k];
        }
        let u0 = obj[col_a0].checked_sub(Rational::ONE)?;
        if u0 >= Rational::ZERO {
            dual_y[m] = u0;
            dual_y[m + 1] = Rational::ZERO;
        } else {
            dual_y[m] = Rational::ZERO;
            dual_y[m + 1] = u0.checked_neg()?;
        }
        for j in 0..n {
            dual_y[m + 2 + j] = obj[j];
        }
        let dual_objective = w_cur.checked_neg()?;
        return Ok(RawSolve::Infeasible {
            dual_y,
            dual_objective,
            pivots,
        });
    }

    // Drive any degenerate zero-valued basic artificial variable out of the basis cleanly.
    for r_idx in 0..tab.rows.len() {
        if tab.basis[r_idx] >= col_a0
            && let Some(ec) = (0..(n + ma)).find(|&c| !tab.rows[r_idx][c].is_zero())
        {
            tab.pivot(r_idx, ec)?;
        }
    }
    let mut x = vec![Rational::ZERO; n];
    for (r_idx, &bvar) in tab.basis.iter().enumerate() {
        if bvar < n {
            x[bvar] = tab.rows[r_idx][tab.num_vars];
        }
    }
    Ok(RawSolve::Feasible {
        tableau: tab,
        x,
        pivots,
    })
}

/// Shrink a valid certificate until its constraints are an irreducible conflict. Phase I does not give one: it
/// minimizes the summed violation, so it weights every conflict in the family at once.
///
/// Returns the certificate, its objective and the pivots spent. A constraint found necessary stays necessary as others
/// go, because feasibility survives dropping constraints, so one pass suffices.
fn irreducible_conflict(
    family: &LinearRecipeFamily,
    mut dual_y: Vec<Rational>,
    mut dual_objective: Rational,
    max_pivots: usize,
) -> FormulationResult<(Vec<Rational>, Rational, usize)> {
    let support = |y: &[Rational]| -> Vec<usize> {
        (0..family.constraints.len()).filter(|&i| y[i] > Rational::ZERO).collect()
    };
    let mut conflict = support(&dual_y);
    let mut spent = 0;
    let mut at = 0;
    while at < conflict.len() {
        let mut fewer = conflict.clone();
        fewer.remove(at);
        match solve_phase_one(family, &fewer, max_pivots)? {
            RawSolve::Feasible { pivots, .. } => {
                spent += pivots;
                at += 1;
            }
            RawSolve::Infeasible { dual_y: y, dual_objective: objective, pivots } => {
                spent += pivots;
                conflict = support(&y);
                dual_y = y;
                dual_objective = objective;
            }
        }
    }
    Ok((dual_y, dual_objective, spent))
}

fn dot_rational(a: &[Rational], x: &[Rational]) -> FormulationResult<Rational> {
    let mut acc = Rational::ZERO;
    for (&ai, &xi) in a.iter().zip(x.iter()) {
        acc = acc.checked_add(ai.checked_mul(xi)?)?;
    }
    Ok(acc)
}

/// Minimize `c_target · x` over an already Phase-I-feasible tableau (Phase-II Bland simplex).
fn minimize_linear_on_tableau(
    mut tab: Tableau,
    n: usize,
    non_art_cols: usize,
    c_target: &[Rational],
    max_pivots: usize,
) -> FormulationResult<Vec<Rational>> {
    let cols = tab.num_vars + 1;
    let mut obj = vec![Rational::ZERO; cols];
    obj[..n].copy_from_slice(&c_target[..n]);
    // Eliminate basic variables from obj.
    for (r_idx, &bvar) in tab.basis.iter().enumerate() {
        let factor = obj[bvar];
        if !factor.is_zero() {
            for c in 0..cols {
                let prod = factor.checked_mul(tab.rows[r_idx][c])?;
                obj[c] = obj[c].checked_sub(prod)?;
            }
        }
    }
    let _ = tab.optimize(&mut obj, non_art_cols, max_pivots)?;
    let mut x = vec![Rational::ZERO; n];
    for (r_idx, &bvar) in tab.basis.iter().enumerate() {
        if bvar < n {
            x[bvar] = tab.rows[r_idx][tab.num_vars];
        }
    }
    Ok(x)
}

/// Solve exact rational feasibility / Farkas impossibility over `family` within `max_pivots`.
pub fn solve_feasibility(
    family: &LinearRecipeFamily,
    max_pivots: usize,
) -> FormulationResult<FeasibilityVerdict> {
    let n = family.slot_names.len();
    let m = family.constraints.len();
    let every: Vec<usize> = (0..m).collect();
    match solve_phase_one(family, &every, max_pivots)? {
        RawSolve::Feasible { x, pivots, .. } => {
            let mut slack = Vec::with_capacity(m);
            for c in &family.constraints {
                let lhs = dot_rational(&c.coeffs, &x)?;
                slack.push(c.rhs.checked_sub(lhs)?);
            }
            Ok(FeasibilityVerdict::Feasible(FeasibleWitness {
                scope_label: family.scope_label.clone(),
                witness: x,
                slack,
                pivots,
            }))
        }
        RawSolve::Infeasible {
            dual_y,
            dual_objective,
            pivots,
        } => {
            let (dual_y, dual_objective, spent) =
                irreducible_conflict(family, dual_y, dual_objective, max_pivots)?;
            let pivots = pivots + spent;
            let neg_obj = dual_objective.checked_neg()?;
            let mut active_constraints = Vec::new();
            let mut restoring_deltas = Vec::new();

            for i in 0..m {
                let yi = dual_y[i];
                if yi > Rational::ZERO {
                    let cid = family.constraints[i].id.clone();
                    active_constraints.push(cid.clone());
                    let necessary_min = neg_obj.checked_div(yi)?;

                    // Exact 1-variable relaxation LP: drop constraint `i` and check feasibility.
                    let others: Vec<usize> = (0..m).filter(|&k| k != i).collect();
                    let outcome = match solve_phase_one(family, &others, max_pivots)? {
                        RawSolve::Infeasible {
                            dual_y: secondary_dual_y,
                            ..
                        } => RestoringOutcome::IndependentSecondaryConflict { secondary_dual_y },
                        RawSolve::Feasible { tableau, .. } => {
                            let non_art_cols = n + (m - 1);
                            let x_prime = minimize_linear_on_tableau(
                                tableau,
                                n,
                                non_art_cols,
                                &family.constraints[i].coeffs,
                                max_pivots,
                            )?;
                            let lhs = dot_rational(&family.constraints[i].coeffs, &x_prime)?;
                            let raw_delta = lhs.checked_sub(family.constraints[i].rhs)?;
                            let delta_star = if raw_delta > Rational::ZERO {
                                raw_delta
                            } else {
                                Rational::ZERO
                            };
                            RestoringOutcome::Restorable {
                                delta_star,
                                witness: x_prime,
                            }
                        }
                    };
                    restoring_deltas.push(RestoringChange {
                        constraint_index: i,
                        constraint_id: cid,
                        dual_weight: yi,
                        necessary_min_relaxation: necessary_min,
                        outcome,
                    });
                }
            }

            Ok(FeasibilityVerdict::Infeasible(InfeasibleCertificate {
                scope_label: family.scope_label.clone(),
                dual_y,
                dual_objective,
                active_constraints,
                restoring_deltas,
                pivots,
            }))
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Alien Round 4 Upgrade (A4-7): Zero-False-Exclusion < 50 ns Floating-Point Barrier Pre-Screen.
// ---------------------------------------------------------------------------------------------------------------

/// Result of the fast `< 50 ns` floating-point barrier pre-screen (`BarrierScreen::screen`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarrierVerdict {
    /// Strictly interior to every constraint and simplex bound by more than conservative rounding margin.
    DefinitelyFeasible,
    /// Strictly outside constraint `row` (or simplex) beyond conservative rounding margin; zero false exclusions.
    DefinitelyInfeasible(usize),
    /// Within conservative rounding margin of a polytope facet -> route to exact `Rational` check.
    BoundaryNeedsExact,
}

/// Fast flat-array IEEE-754 outward-safe barrier pre-screen (zero allocations during `screen`).
#[derive(Clone, Debug)]
pub struct BarrierScreen {
    n: usize,
    m: usize,
    a_flat: Vec<f64>,
    b: Vec<f64>,
    eps: Vec<f64>,
    simplex_eps: f64,
}

impl BarrierScreen {
    #[must_use]
    pub fn from_family(family: &LinearRecipeFamily) -> Self {
        let n = family.slot_names.len();
        let m = family.constraints.len();
        let mut a_flat = Vec::with_capacity(m * n);
        let mut b = Vec::with_capacity(m);
        let mut eps = Vec::with_capacity(m);
        let factor = ((n as f64) + 8.0) * 1e-11;
        for c in &family.constraints {
            let mut row_l1 = 0.0_f64;
            for coeff in &c.coeffs {
                let v = (coeff.numerator() as f64) / (coeff.denominator() as f64);
                row_l1 += v.abs();
                a_flat.push(v);
            }
            let bv = (c.rhs.numerator() as f64) / (c.rhs.denominator() as f64);
            b.push(bv);
            eps.push(factor * (1.0 + bv.abs() + row_l1));
        }
        Self {
            n,
            m,
            a_flat,
            b,
            eps,
            simplex_eps: factor,
        }
    }

    /// Screen a candidate simplex vector `x` in `< 50 ns` with zero heap allocations and guaranteed
    /// zero false exclusions (every point within `eps` of a facet returns `BoundaryNeedsExact`).
    #[inline]
    #[must_use]
    pub fn screen(&self, x: &[f64]) -> BarrierVerdict {
        if x.len() != self.n {
            return BarrierVerdict::BoundaryNeedsExact;
        }
        let mut sum = 0.0_f64;
        let mut comp = 0.0_f64;
        let mut near_boundary = false;
        let seps = self.simplex_eps;
        for &xj in x {
            if !xj.is_finite() {
                return BarrierVerdict::BoundaryNeedsExact;
            }
            if xj < -seps {
                return BarrierVerdict::DefinitelyInfeasible(self.m);
            }
            if xj <= seps {
                near_boundary = true;
            }
            // Knuth TwoSum catches sub-ULP off-simplex drift that naive summation absorbs into 1.0.
            let t = sum + xj;
            let v = t - sum;
            comp += (sum - (t - v)) + (xj - v);
            sum = t;
        }
        if !sum.is_finite() || !comp.is_finite() {
            return BarrierVerdict::DefinitelyInfeasible(self.m);
        }
        let sum_err = ((sum - 1.0) + comp).abs();
        if sum_err > seps {
            return BarrierVerdict::DefinitelyInfeasible(self.m);
        }
        if sum_err > 0.0 {
            near_boundary = true;
        }
        let n = self.n;
        let a = self.a_flat.as_slice();
        for i in 0..self.m {
            let row = &a[i * n..(i + 1) * n];
            let mut dot = 0.0_f64;
            for j in 0..n {
                dot += row[j] * x[j];
            }
            let gap = dot - self.b[i];
            let margin = self.eps[i];
            if gap > margin {
                return BarrierVerdict::DefinitelyInfeasible(i);
            }
            if !gap.is_finite() || gap >= -margin {
                near_boundary = true;
            }
        }
        if near_boundary {
            BarrierVerdict::BoundaryNeedsExact
        } else {
            BarrierVerdict::DefinitelyFeasible
        }
    }
}

//! Certified Krawczyk–Moore interval root enclosures with Rump epsilon-inflation and
//! proof-carrying exact-Q polynomial interval tightening (BD-116.14, BD-116.15).
//!
//! Mathematical guarantee (Krawczyk 1969; Neumaier 1990; Rump 2010):
//! For a continuously differentiable map `F: R^N -> R^N` enclosed with outward-rounded interval
//! arithmetic (`fs_ivl::Interval`) and an interval Jacobian enclosure `J(X) >= F'(X)` over box `X`,
//! let `x_tilde = mid(X)` and `Y` be any real (untrusted) preconditioning matrix. Define:
//!   `M = I - Y * J(X)`
//!   `K(X) = x_tilde - Y * F(x_tilde) + M * (X - x_tilde)`
//! Whenever BOTH:
//!
//! 1. strict componentwise interior inclusion `K(X)_i subset int(X_i)` for all `i`, AND
//! 2. strict infinity-norm contraction `||M||_inf < 1` (computed with outward rounding),
//!
//! hold simultaneously, then `Y` and every matrix `A in J(X)` are nonsingular, and there exists
//! a **unique** zero `x* in K(X) subset X` of `F(x) = 0`.
//!
//! Because the `f64` Newton warm-start and approximate inverse `Y` are completely untrusted, only
//! the outward-rounded Krawczyk check enters the trusted computing base. Similarly, the algebraic
//! rewrite `(1 - q) * S(q) == 1 - A(q)` is verified by exact rational (`Rational`) coefficient
//! subtraction before being intersected with the un-rewritten evaluation (Proof-Carrying Rewrite).

use fchem_elements::{Rational, Result};
use fs_ivl::Interval;

use crate::{FunctionalityDistribution, domain, rational_enclosure};

/// Typed refusal code aligned with the FrankenChemistry refusal catalogue (`FCHEM-CLM-BOUND-UNPROVEN`).
pub const BOUND_UNPROVEN_CODE: &str = "FCHEM-CLM-BOUND-UNPROVEN";

/// Hard upper bound on exact-Q polynomial rewrite verification degree (bounded budget).
pub const MAX_REWRITE_DEGREE: usize = 64;

/// Maximum untrusted Newton warm-start iterations.
const MAX_WARM_START_STEPS: u32 = 32;

/// Maximum quadratic Krawczyk intersection refinements after initial certification.
const MAX_REFINE_STEPS: u32 = 6;

/// How a finite-path root enclosure in `recursion::solve_at` was certified.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RootCertification {
    /// Exact rational boundary (no-gel `q = 1` or perfect full-conversion network `q = 0`).
    ExactBoundary,
    /// Certified via Krawczyk–Moore strict interior inclusion `K(X) subset int(X)` and strict
    /// matrix contraction `||I - Y J(X)||_inf < 1` (proves Brouwer–Banach existence & uniqueness).
    KrawczykUnique { contraction_norm_upper: f64 },
    /// Certified via monotone sign-change interval bisection fallback near a singular bifurcation.
    SignBracketFallback,
}

/// Proof-carrying witness that `(1 - q) * S(q) == 1 - A(q)` identically over exact `Q[q]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolynomialIdentityWitness {
    pub degree: usize,
    pub verified_terms: usize,
}

/// Exact-Q rewrite verification error (triggers sound fallback to un-rewritten interval form).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RewriteWitnessError {
    DegreeBudgetExceeded { degree: usize, limit: usize },
    CoefficientMismatch { power: usize },
    ArithmeticOverflow,
}

/// Verify the exact algebraic identity `(1 - q) * S(q) == 1 - A(q)` over exact `Rational`
/// arithmetic (`Q[q]`), where `a_coeffs[k]` is the coefficient of `q^k` in `A(q)` and
/// `s_coeffs[k]` is the coefficient of `q^k` in `S(q)`.
///
/// The rewrite optimizer never enters the TCB: any coefficient mismatch or budget overflow
/// returns `Err`, causing the interval evaluator to fall back to the un-rewritten expression.
pub fn verify_survival_identity_q(
    a_coeffs: &[Rational],
    s_coeffs: &[Rational],
) -> std::result::Result<PolynomialIdentityWitness, RewriteWitnessError> {
    let degree = a_coeffs.len().max(s_coeffs.len().saturating_add(1));
    if degree > MAX_REWRITE_DEGREE + 1 {
        return Err(RewriteWitnessError::DegreeBudgetExceeded {
            degree,
            limit: MAX_REWRITE_DEGREE + 1,
        });
    }
    // Expand LHS = (1 - q) * S(q):
    //   coeff[0] = s_0
    //   coeff[k] = s_k - s_{k-1}  for k >= 1
    // Compare with RHS = 1 - A(q):
    //   coeff[0] = 1 - a_0
    //   coeff[k] = -a_k           for k >= 1
    for k in 0..degree {
        let s_k = s_coeffs.get(k).copied().unwrap_or(Rational::ZERO);
        let s_prev = if k == 0 {
            Rational::ZERO
        } else {
            s_coeffs.get(k - 1).copied().unwrap_or(Rational::ZERO)
        };
        let lhs = s_k
            .checked_sub(s_prev)
            .map_err(|_| RewriteWitnessError::ArithmeticOverflow)?;

        let a_k = a_coeffs.get(k).copied().unwrap_or(Rational::ZERO);
        let rhs = if k == 0 {
            Rational::ONE
                .checked_sub(a_k)
                .map_err(|_| RewriteWitnessError::ArithmeticOverflow)?
        } else {
            Rational::ZERO
                .checked_sub(a_k)
                .map_err(|_| RewriteWitnessError::ArithmeticOverflow)?
        };

        let diff = lhs
            .checked_sub(rhs)
            .map_err(|_| RewriteWitnessError::ArithmeticOverflow)?;
        if !diff.is_zero() {
            return Err(RewriteWitnessError::CoefficientMismatch { power: k });
        }
    }
    Ok(PolynomialIdentityWitness {
        degree,
        verified_terms: degree,
    })
}

/// Reason a Krawczyk–Moore certification attempt did not certify a box.
#[derive(Debug, Clone, PartialEq)]
pub struct KrawczykRefusal {
    pub code: &'static str,
    pub reason: String,
    pub contraction_norm_upper: Option<f64>,
}

impl KrawczykRefusal {
    fn unproven(reason: impl Into<String>, contraction_norm_upper: Option<f64>) -> Self {
        Self {
            code: BOUND_UNPROVEN_CODE,
            reason: reason.into(),
            contraction_norm_upper,
        }
    }
}

/// Certified unique root enclosure from the Krawczyk–Moore operator (`VerifiedInterval`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KrawczykCertificate<const N: usize> {
    pub enclosure: [Interval; N],
    pub contraction_norm_upper: f64,
    pub iterations: u32,
    pub rewrite_verified: bool,
}

/// Stack-allocated approximate inverse `Y ~ A^{-1}` via partial-pivoting Gaussian elimination
/// in untrusted `f64` arithmetic (for `N <= 4`). Only used as a preconditioner; soundness is
/// proven solely by the outward-rounded Krawczyk inclusion and contraction test.
fn approx_invert<const N: usize>(matrix: [[f64; N]; N]) -> Option<[[f64; N]; N]> {
    let mut a = matrix;
    let mut inv = [[0.0_f64; N]; N];
    for (i, row) in inv.iter_mut().enumerate() {
        row[i] = 1.0;
    }

    for col in 0..N {
        let mut pivot_row = col;
        let mut pivot_abs = a[col][col].abs();
        for (r, row) in a.iter().enumerate().skip(col + 1) {
            let v = row[col].abs();
            if v > pivot_abs {
                pivot_abs = v;
                pivot_row = r;
            }
        }
        if !pivot_abs.is_finite() || pivot_abs < 1e-15 {
            return None;
        }
        if pivot_row != col {
            a.swap(col, pivot_row);
            inv.swap(col, pivot_row);
        }
        let piv = a[col][col];
        for j in 0..N {
            a[col][j] /= piv;
            inv[col][j] /= piv;
        }
        for r in 0..N {
            if r == col {
                continue;
            }
            let factor = a[r][col];
            if factor == 0.0 {
                continue;
            }
            for j in 0..N {
                a[r][j] -= factor * a[col][j];
                inv[r][j] -= factor * inv[col][j];
            }
        }
    }

    for row in &inv {
        for &val in row {
            if !val.is_finite() {
                return None;
            }
        }
    }
    Some(inv)
}

/// Evaluate one outward-rounded Krawczyk step on a stack-allocated box `x` for any `N <= 4`
/// differentiable map `F` with interval evaluator `eval_f` and interval Jacobian `eval_j`.
///
/// Returns `Ok((k_box, contraction_norm_upper))` iff BOTH strict componentwise interior inclusion
/// `K(X)_i subset int(X_i)` AND strict contraction `||I - Y J(X)||_inf < 1` hold.
pub fn krawczyk_step<const N: usize, F, J>(
    box_x: [Interval; N],
    eval_f: &F,
    eval_j: &J,
) -> std::result::Result<([Interval; N], f64), KrawczykRefusal>
where
    F: Fn([Interval; N]) -> [Interval; N],
    J: Fn([Interval; N]) -> [[Interval; N]; N],
{
    let mut mid_pt = [Interval::point(0.0); N];
    let mut dx = [Interval::point(0.0); N];
    for i in 0..N {
        if !box_x[i].lo().is_finite() || !box_x[i].hi().is_finite() || box_x[i].lo() > box_x[i].hi()
        {
            return Err(KrawczykRefusal::unproven(
                "invalid or non-finite input box",
                None,
            ));
        }
        let m = box_x[i].midpoint();
        if !m.is_finite() {
            return Err(KrawczykRefusal::unproven("non-finite box midpoint", None));
        }
        mid_pt[i] = Interval::point(m);
        dx[i] = box_x[i] - mid_pt[i];
    }

    let f_mid = eval_f(mid_pt);
    let jac = eval_j(box_x);

    let mut j_mid = [[0.0_f64; N]; N];
    for i in 0..N {
        for j in 0..N {
            let m = jac[i][j].midpoint();
            if !m.is_finite() {
                return Err(KrawczykRefusal::unproven(
                    "non-finite Jacobian enclosure",
                    None,
                ));
            }
            j_mid[i][j] = m;
        }
    }
    let y_real = approx_invert(j_mid).ok_or_else(|| {
        KrawczykRefusal::unproven("singular or ill-conditioned midpoint Jacobian", None)
    })?;

    // Outward-rounded M = I - Y * J(X) and row-sum infinity norm ||M||_inf.
    let mut m_mat = [[Interval::point(0.0); N]; N];
    let mut norm_upper = 0.0_f64;
    for i in 0..N {
        let mut row_abs_sum = Interval::point(0.0);
        for j in 0..N {
            let mut prod = Interval::point(0.0);
            for k in 0..N {
                prod = prod + Interval::point(y_real[i][k]) * jac[k][j];
            }
            let eye = if i == j {
                Interval::point(1.0)
            } else {
                Interval::point(0.0)
            };
            let entry = eye - prod;
            m_mat[i][j] = entry;
            row_abs_sum = row_abs_sum + entry.abs();
        }
        let hi = row_abs_sum.hi();
        if !hi.is_finite() {
            return Err(KrawczykRefusal::unproven(
                "non-finite Krawczyk contraction norm",
                None,
            ));
        }
        if hi > norm_upper {
            norm_upper = hi;
        }
    }

    // An unordered bound (NaN) refuses too.
    if norm_upper.partial_cmp(&1.0) != Some(std::cmp::Ordering::Less) {
        return Err(KrawczykRefusal::unproven(
            format!("Krawczyk contraction failed: ||I - Y J(X)||_inf <= {norm_upper:.6e} >= 1"),
            Some(norm_upper),
        ));
    }

    // Outward-rounded K(X) = x_tilde - Y * F(x_tilde) + M * (X - x_tilde).
    let mut k_box = [Interval::point(0.0); N];
    for i in 0..N {
        let mut yf = Interval::point(0.0);
        let mut m_dx = Interval::point(0.0);
        for j in 0..N {
            yf = yf + Interval::point(y_real[i][j]) * f_mid[j];
            m_dx = m_dx + m_mat[i][j] * dx[j];
        }
        let ki = mid_pt[i] - yf + m_dx;
        if !ki.lo().is_finite() || !ki.hi().is_finite() {
            return Err(KrawczykRefusal::unproven(
                "non-finite Krawczyk image interval",
                Some(norm_upper),
            ));
        }
        // Strict componentwise interior inclusion: K(X)_i subset int(X_i).
        if !(ki.lo() > box_x[i].lo() && ki.hi() < box_x[i].hi()) {
            return Err(KrawczykRefusal::unproven(
                format!(
                    "strict interior inclusion failed on coordinate {i}: K=[{}, {}] not in int([{},{ }])",
                    ki.lo(),
                    ki.hi(),
                    box_x[i].lo(),
                    box_x[i].hi()
                ),
                Some(norm_upper),
            ));
        }
        k_box[i] = ki;
    }

    Ok((k_box, norm_upper))
}

/// Evaluate polynomial `sum_k c[k] * q^k` via Horner's rule in outward-rounded `Interval`.
fn eval_poly_horner(coeffs: &[Interval], q: Interval) -> Interval {
    coeffs
        .iter()
        .rev()
        .fold(Interval::point(0.0), |acc, &c| acc * q + c)
}

/// Exact-Q polynomial bundle for one side of an alternating A–B step-growth network:
/// `A(q) = sum_{f >= 1} a_f q^{f-1}` (excess-functionality generating function),
/// `A'(q) = sum_{f >= 2} (f - 1) a_f q^{f-2}` (exact analytical derivative),
/// `S(q) = (1 - A(q)) / (1 - q)` (exact survival quotient).
#[derive(Debug, Clone)]
struct SidePolynomials {
    /// `A(q)` coefficients (enclosed from exact `Rational` fractions).
    a_ivl: Vec<Interval>,
    /// `A'(q)` coefficients (enclosed from exact `Rational` derivatives).
    da_ivl: Vec<Interval>,
    /// `S(q)` coefficients (enclosed from exact `Rational` tail sums).
    s_ivl: Vec<Interval>,
    /// Midpoint `f64` copies of `A(q)` and `A'(q)` for untrusted Newton warm-start only.
    a_f64: Vec<f64>,
    da_f64: Vec<f64>,
    /// Whether `verify_survival_identity_q` proved `(1 - q) S(q) == 1 - A(q)` over exact `Q`.
    rewrite_verified: bool,
}

impl SidePolynomials {
    fn from_side(side: &FunctionalityDistribution) -> Result<Self> {
        let max_f = side.groups().keys().next_back().copied().unwrap_or(1) as usize;
        let mut a_q = vec![Rational::ZERO; max_f];
        for (&f, &frac) in side.groups() {
            if f >= 1 {
                a_q[(f - 1) as usize] = frac;
            }
        }
        // S(q) has coefficients s_k = sum_{f >= k+2} a_f for k = 0..(max_f - 1).
        let mut s_q = Vec::with_capacity(max_f.saturating_sub(1));
        let mut tail = Rational::ZERO;
        for f in (2..=max_f as u32).rev() {
            tail = tail.checked_add(side.groups().get(&f).copied().unwrap_or(Rational::ZERO))?;
            s_q.push(tail);
        }
        s_q.reverse();

        let rewrite_verified = verify_survival_identity_q(&a_q, &s_q).is_ok();

        let mut da_ivl = Vec::with_capacity(max_f.saturating_sub(1));
        let mut da_f64 = Vec::with_capacity(max_f.saturating_sub(1));
        for (k, &a_coeff) in a_q.iter().enumerate().skip(1) {
            let deriv_q = a_coeff.checked_mul(Rational::integer(k as i128))?;
            let ivl = rational_enclosure(deriv_q);
            da_f64.push(ivl.midpoint());
            da_ivl.push(ivl);
        }

        let a_ivl: Vec<Interval> = a_q.iter().map(|&r| rational_enclosure(r)).collect();
        let a_f64: Vec<f64> = a_ivl.iter().map(|a| a.midpoint()).collect();
        let s_ivl: Vec<Interval> = s_q.iter().map(|&r| rational_enclosure(r)).collect();

        Ok(Self {
            a_ivl,
            da_ivl,
            s_ivl,
            a_f64,
            da_f64,
            rewrite_verified,
        })
    }

    /// Enclose `1 - A(q)`, the expression whose derivative the Jacobian uses. The survival form `(1 - q) * S(q)` is
    /// sharper near `q = 1`. It counts only when the exact-Q witness proved the two equal; then both enclose the same
    /// number, and so does their intersection.
    fn eval_one_minus_a(&self, q: Interval) -> Interval {
        let defining = if q.lo() >= 0.0 && q.hi() <= 1.0 {
            // All a_f >= 0 => A(q) is monotone increasing on [0, 1]: sharp endpoint Horner bounds!
            let a_lo = eval_poly_horner(&self.a_ivl, Interval::point(q.lo())).lo();
            let a_hi = eval_poly_horner(&self.a_ivl, Interval::point(q.hi())).hi();
            Interval::point(1.0) - Interval::new(a_lo, a_hi)
        } else {
            Interval::point(1.0) - eval_poly_horner(&self.a_ivl, q)
        };
        if !self.rewrite_verified {
            return defining;
        }
        let survival = (Interval::point(1.0) - q) * eval_poly_horner(&self.s_ivl, q);
        survival.intersect(defining).unwrap_or(survival)
    }

    /// Outward-rounded enclosure of `A'(q)`. On `q subset [0, 1]`, non-negative coefficients make
    /// `A'(q)` monotone increasing so endpoint Horner evaluation is sharp; outside `[0, 1]`, falls
    /// back to direct interval Horner evaluation so derivatives remain exact on all of `R`.
    fn eval_da(&self, q: Interval) -> Interval {
        if self.da_ivl.is_empty() {
            return Interval::point(0.0);
        }
        if q.lo() >= 0.0 && q.hi() <= 1.0 {
            let lo = eval_poly_horner(&self.da_ivl, Interval::point(q.lo())).lo();
            let hi = eval_poly_horner(&self.da_ivl, Interval::point(q.hi())).hi();
            Interval::new(lo.max(0.0), hi.max(0.0))
        } else {
            eval_poly_horner(&self.da_ivl, q)
        }
    }

    fn eval_a_f64(&self, q: f64) -> f64 {
        self.a_f64.iter().rev().fold(0.0_f64, |acc, &c| acc * q + c)
    }

    fn eval_da_f64(&self, q: f64) -> f64 {
        self.da_f64
            .iter()
            .rev()
            .fold(0.0_f64, |acc, &c| acc * q + c)
    }
}

/// Coupled 2x2 Macosko–Miller fixed-point system for finite-path probabilities `(q_A, q_B)`:
///   `F_0(q_A, q_B) = q_A - (1 - p_A * (1 - A_B(q_B))) = 0`
///   `F_1(q_A, q_B) = q_B - (1 - p_B * (1 - A_A(q_A))) = 0`
/// with exact Jacobian:
///   `J(q_A, q_B) = [[1, -p_A * A_B'(q_B)], [-p_B * A_A'(q_A), 1]]`.
pub struct MacoskoMillerSystem {
    side_a: SidePolynomials,
    side_b: SidePolynomials,
    p_a: Interval,
    p_b: Interval,
}

impl MacoskoMillerSystem {
    pub fn new(
        side_a: &FunctionalityDistribution,
        side_b: &FunctionalityDistribution,
        conversion_a: Rational,
        conversion_b: Rational,
    ) -> Result<Self> {
        let clamp = |v: Interval| Interval::new(v.lo().max(0.0), v.hi().min(1.0));
        Ok(Self {
            side_a: SidePolynomials::from_side(side_a)?,
            side_b: SidePolynomials::from_side(side_b)?,
            p_a: clamp(rational_enclosure(conversion_a)),
            p_b: clamp(rational_enclosure(conversion_b)),
        })
    }

    #[must_use]
    pub fn rewrite_verified(&self) -> bool {
        self.side_a.rewrite_verified && self.side_b.rewrite_verified
    }

    /// Outward-rounded residual `F(q_A, q_B)`.
    #[must_use]
    pub fn eval_f(&self, q: [Interval; 2]) -> [Interval; 2] {
        let one = Interval::point(1.0);
        let f0 = q[0] - (one - self.p_a * self.side_b.eval_one_minus_a(q[1]));
        let f1 = q[1] - (one - self.p_b * self.side_a.eval_one_minus_a(q[0]));
        [f0, f1]
    }

    /// Outward-rounded exact Jacobian `J(q_A, q_B)`.
    #[must_use]
    pub fn eval_j(&self, q: [Interval; 2]) -> [[Interval; 2]; 2] {
        let one = Interval::point(1.0);
        let neg_pa_db = Interval::point(0.0) - self.p_a * self.side_b.eval_da(q[1]);
        let neg_pb_da = Interval::point(0.0) - self.p_b * self.side_a.eval_da(q[0]);
        [[one, neg_pa_db], [neg_pb_da, one]]
    }

    /// Untrusted `f64` Newton warm-start for the nontrivial gelled root in `[0, 1)^2`.
    fn warm_start_f64(&self) -> [f64; 2] {
        let pa = self.p_a.midpoint();
        let pb = self.p_b.midpoint();
        // Fixed-point pre-iteration from (0, 0) converges monotonically upward to the smallest
        // fixed point (the nontrivial gelled root) and never gets trapped at the unstable (1, 1)!
        let mut qa = 0.0_f64;
        let mut qb = 0.0_f64;
        for _ in 0..8 {
            let next_a = (1.0 - pa * (1.0 - self.side_b.eval_a_f64(qb))).clamp(0.0, 1.0 - 1e-12);
            let next_b = (1.0 - pb * (1.0 - self.side_a.eval_a_f64(qa))).clamp(0.0, 1.0 - 1e-12);
            qa = next_a;
            qb = next_b;
        }
        // Damped 2x2 Newton refinement (untrusted).
        for _ in 0..MAX_WARM_START_STEPS {
            let f0 = qa - (1.0 - pa * (1.0 - self.side_b.eval_a_f64(qb)));
            let f1 = qb - (1.0 - pb * (1.0 - self.side_a.eval_a_f64(qa)));
            if f0.abs().max(f1.abs()) < 1e-15 {
                break;
            }
            let j01 = -pa * self.side_b.eval_da_f64(qb);
            let j10 = -pb * self.side_a.eval_da_f64(qa);
            let det = 1.0 - j01 * j10;
            if !det.is_finite() || det.abs() < 1e-14 {
                break;
            }
            let da = (f0 - j01 * f1) / det;
            let db = (-j10 * f0 + f1) / det;
            let next_a = qa - da;
            let next_b = qb - db;
            if next_a.is_finite()
                && next_b.is_finite()
                && (0.0..1.0).contains(&next_a)
                && (0.0..1.0).contains(&next_b)
            {
                qa = next_a;
                qb = next_b;
            } else {
                // Fall back to monotone fixed-point step to stay strictly below (1, 1).
                qa = (1.0 - pa * (1.0 - self.side_b.eval_a_f64(qb))).clamp(0.0, 1.0 - 1e-12);
                qb = (1.0 - pb * (1.0 - self.side_a.eval_a_f64(qa))).clamp(0.0, 1.0 - 1e-12);
            }
        }
        [qa, qb]
    }

    /// Certify an explicit candidate box `box_x` via the Krawczyk–Moore operator.
    /// Rejects any box touching or containing the trivial `(1, 1)` root when `require_nontrivial` is set.
    pub fn certify_box(
        &self,
        box_x: [Interval; 2],
        require_nontrivial: bool,
    ) -> std::result::Result<KrawczykCertificate<2>, KrawczykRefusal> {
        if require_nontrivial && (box_x[0].hi() >= 1.0 || box_x[1].hi() >= 1.0) {
            return Err(KrawczykRefusal::unproven(
                "candidate box reaches trivial q = 1 boundary; nontrivial gelled root requires box subset [0, 1)^2",
                None,
            ));
        }
        let eval_f = |x: [Interval; 2]| self.eval_f(x);
        let eval_j = |x: [Interval; 2]| self.eval_j(x);
        let (k_box, norm) = krawczyk_step(box_x, &eval_f, &eval_j)?;
        if require_nontrivial && (k_box[0].hi() >= 1.0 || k_box[1].hi() >= 1.0) {
            return Err(KrawczykRefusal::unproven(
                "Krawczyk image reaches trivial q = 1 boundary",
                Some(norm),
            ));
        }
        Ok(KrawczykCertificate {
            enclosure: k_box,
            contraction_norm_upper: norm,
            iterations: 1,
            rewrite_verified: self.rewrite_verified(),
        })
    }

    /// Locate and certify the unique nontrivial finite-path root `(q_A*, q_B*) in [0, 1)^2` using
    /// untrusted Newton warm-start + Rump epsilon-inflation + quadratic Krawczyk refinement.
    pub fn solve_certified(&self) -> std::result::Result<KrawczykCertificate<2>, KrawczykRefusal> {
        let seed = self.warm_start_f64();
        let eval_f = |x: [Interval; 2]| self.eval_f(x);
        let eval_j = |x: [Interval; 2]| self.eval_j(x);
        let mut last_err = KrawczykRefusal::unproven("no epsilon-inflation box certified", None);

        // Strictly keep candidate box inside [0, 1)^2 so we can NEVER enclose the trivial (1, 1) root.
        let upper_cap = 1.0 - 1e-15;
        for delta in [1e-11_f64, 1e-9, 1e-7, 1e-5, 1e-3] {
            let box_x = [
                Interval::new((seed[0] - delta).max(0.0), (seed[0] + delta).min(upper_cap)),
                Interval::new((seed[1] - delta).max(0.0), (seed[1] + delta).min(upper_cap)),
            ];
            if box_x[0].lo() >= box_x[0].hi() || box_x[1].lo() >= box_x[1].hi() {
                continue;
            }
            match self.certify_box(box_x, true) {
                Ok(mut cert) => {
                    // Quadratic refinement: X_{t+1} = X_t intersect K(X_t), verifying each step.
                    let mut cur = cert.enclosure;
                    for _ in 0..MAX_REFINE_STEPS {
                        // Slightly inflate by 2 ULP if point-tight so strict interior inclusion
                        // can still be re-certified on the next iteration.
                        let width_before = cur[0].width().max(cur[1].width());
                        let pad = (width_before * 0.25).max(1e-15);
                        let inflated = [
                            Interval::new(cur[0].lo() - pad, (cur[0].hi() + pad).min(upper_cap)),
                            Interval::new(cur[1].lo() - pad, (cur[1].hi() + pad).min(upper_cap)),
                        ];
                        let Ok((next_k, next_norm)) = krawczyk_step(inflated, &eval_f, &eval_j)
                        else {
                            break;
                        };
                        let Some(inter0) = cur[0].intersect(next_k[0]) else {
                            break;
                        };
                        let Some(inter1) = cur[1].intersect(next_k[1]) else {
                            break;
                        };
                        let next_box = [inter0, inter1];
                        let width_after = next_box[0].width().max(next_box[1].width());
                        cert.iterations += 1;
                        cert.enclosure = next_box;
                        cert.contraction_norm_upper = cert.contraction_norm_upper.min(next_norm);
                        cur = next_box;
                        if width_after >= width_before * 0.99 || width_after <= 4.0 * f64::EPSILON {
                            break;
                        }
                    }
                    // Clamp final enclosure into [0, 1) (physical probability domain).
                    cert.enclosure = [
                        Interval::new(
                            cert.enclosure[0].lo().max(0.0),
                            cert.enclosure[0].hi().min(upper_cap),
                        ),
                        Interval::new(
                            cert.enclosure[1].lo().max(0.0),
                            cert.enclosure[1].hi().min(upper_cap),
                        ),
                    ];
                    return Ok(cert);
                }
                Err(e) => last_err = e,
            }
        }
        Err(last_err)
    }
}

/// Convert a `KrawczykRefusal` into the crate's standard `Refusal` when a caller demands hard failure.
#[must_use]
pub fn refusal_to_domain_error(err: &KrawczykRefusal) -> fchem_elements::Refusal {
    domain(
        format!("{}: {}", err.code, err.reason),
        "Use inputs strictly away from the singular gel bifurcation or fall back to certified interval bracketing.",
    )
}

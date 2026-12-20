//! Independent zero-solver `O(mn)` exact rational verifier for primal simplex feasibility and
//! dual Farkas impossibility certificates (FW-71.07; GOAL-43, NS-41; `formal/FChem/Farkas.lean`).
//!
//! Strictly invokes ZERO solver routines and operates purely over checked `i128`
//! [`fchem_elements::Rational`] values, strictly scoped to the declared canonical matrix `M x <= d`.

use fchem_elements::Rational;

use crate::refusal::{Refusal, RefusalCode, Result};

/// Verified scope receipt returned by [`verify_primal_simplex`] or [`verify_farkas_certificate`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FarkasVerification {
    scope_label: String,
    rows: usize,
    cols: usize,
    dual_objective: Option<Rational>,
}

impl FarkasVerification {
    #[must_use]
    pub fn scope_label(&self) -> &str {
        &self.scope_label
    }
    #[must_use]
    pub const fn rows(&self) -> usize {
        self.rows
    }
    #[must_use]
    pub const fn cols(&self) -> usize {
        self.cols
    }
    #[must_use]
    pub const fn dual_objective(&self) -> Option<Rational> {
        self.dual_objective
    }
}

fn scope_err(msg: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::WitnessScope,
        msg,
        "Supply a non-blank declared linear family scope with matching matrix/vector dimensions.",
    )
}

fn deny(msg: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::VerifierDeny,
        msg,
        "Supply a valid exact rational witness (x >= 0, sum x = 1, M x <= d) or Farkas dual (y >= 0, y^T M = 0, y^T d < 0).",
    )
}

fn check_matrix_dims(scope_label: &str, m: &[Vec<Rational>], d: &[Rational]) -> Result<usize> {
    if scope_label.trim().is_empty() || m.is_empty() || m.len() != d.len() {
        return Err(scope_err(
            "Farkas verifier requires non-blank scope_label and non-empty M, d of equal row count",
        ));
    }
    let cols = m[0].len();
    if cols == 0 || m.iter().any(|r| r.len() != cols) {
        return Err(scope_err("Farkas verifier matrix M has empty or ragged rows"));
    }
    Ok(cols)
}

/// Zero-solver `O(mn)` exact verifier for primal simplex feasibility (`x >= 0`, `sum x = 1`, `M x <= d`).
pub fn verify_primal_simplex(
    scope_label: &str,
    m: &[Vec<Rational>],
    d: &[Rational],
    x: &[Rational],
) -> Result<FarkasVerification> {
    let cols = check_matrix_dims(scope_label, m, d)?;
    if x.len() != cols {
        return Err(scope_err(format!("witness length {} != matrix cols {cols}", x.len())));
    }
    let mut sum = Rational::ZERO;
    for (j, &xj) in x.iter().enumerate() {
        if xj < Rational::ZERO {
            return Err(deny(format!("primal witness x[{j}] = {xj} < 0")));
        }
        sum = sum.checked_add(xj)?;
    }
    if sum != Rational::ONE {
        return Err(deny(format!("primal witness simplex sum {sum} != 1")));
    }
    for (i, row) in m.iter().enumerate() {
        let mut lhs = Rational::ZERO;
        for (&a, &xj) in row.iter().zip(x.iter()) {
            let p = a.checked_mul(xj)?;
            lhs = lhs.checked_add(p)?;
        }
        if lhs > d[i] {
            return Err(deny(format!("primal witness violates row {i}: {lhs} > {}", d[i])));
        }
    }
    Ok(FarkasVerification {
        scope_label: scope_label.to_owned(),
        rows: m.len(),
        cols,
        dual_objective: None,
    })
}

/// Zero-solver `O(mn)` exact verifier for a Farkas impossibility certificate
/// (`y >= 0`, `y^T M == 0`, `y^T d < 0`), mirroring `formal/FChem/Farkas.lean::checkFarkas`.
pub fn verify_farkas_certificate(
    scope_label: &str,
    m: &[Vec<Rational>],
    d: &[Rational],
    y: &[Rational],
) -> Result<FarkasVerification> {
    let cols = check_matrix_dims(scope_label, m, d)?;
    if y.len() != m.len() {
        return Err(scope_err(format!("dual length {} != matrix rows {}", y.len(), m.len())));
    }
    for (i, &yi) in y.iter().enumerate() {
        if yi < Rational::ZERO {
            return Err(deny(format!("Farkas dual entry y[{i}] = {yi} < 0")));
        }
    }
    for j in 0..cols {
        let mut col_sum = Rational::ZERO;
        for (i, row) in m.iter().enumerate() {
            if !y[i].is_zero() && !row[j].is_zero() {
                let p = y[i].checked_mul(row[j])?;
                col_sum = col_sum.checked_add(p)?;
            }
        }
        if !col_sum.is_zero() {
            return Err(deny(format!("Farkas dual fails y^T M = 0 at column {j}: {col_sum}")));
        }
    }
    let mut y_dot_d = Rational::ZERO;
    for (i, &yi) in y.iter().enumerate() {
        if !yi.is_zero() && !d[i].is_zero() {
            let p = yi.checked_mul(d[i])?;
            y_dot_d = y_dot_d.checked_add(p)?;
        }
    }
    if !(y_dot_d < Rational::ZERO) {
        return Err(deny(format!("Farkas dual fails strict negativity y^T d < 0: got {y_dot_d}")));
    }
    Ok(FarkasVerification {
        scope_label: scope_label.to_owned(),
        rows: m.len(),
        cols,
        dual_objective: Some(y_dot_d),
    })
}

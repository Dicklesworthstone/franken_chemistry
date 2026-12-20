//! Seeded Sliced Wasserstein-1 covariate-shift certification & exact 1D Kantorovich-Rubinstein
//! bound (`FW-72.09`; Family 24).
//!
//! Uses `fs_math::det::{ln, sin_cos, sqrt}` exclusively (zero platform-libm transcendentals;
//! `G-VV-CG5-03` cross-ISA deterministic). Strictly an `Estimated`-rung diagnostic; never mints
//! `Validated` authority.

use std::collections::BTreeSet;

use crate::refs::DependenceGroupRef;
use crate::refusal::{Refusal, RefusalCode, Result};

/// Fixed projection count for budgeted `O(K N log N)` Sliced-W1 certification.
pub const DEFAULT_PROJECTIONS: usize = 64;
/// Minimum distinct dependence clusters required per distribution.
pub const MIN_CLUSTERS: usize = 8;

const PROJ_DOMAIN: &str = "org.franken-chemistry.sliced-w1.proj.v1";

/// One dependence-cluster feature summary bound to a 32-byte [`DependenceGroupRef`].
#[derive(Clone, Debug, PartialEq)]
pub struct ClusterPoint {
    group: DependenceGroupRef,
    features: Vec<f64>,
}

impl ClusterPoint {
    /// Construct a finite non-empty cluster summary point.
    pub fn new(group: DependenceGroupRef, features: Vec<f64>) -> Result<Self> {
        if features.is_empty() || !features.iter().all(|x| x.is_finite()) {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "cluster feature vector must be non-empty and finite",
                "Supply finite numeric coordinates for every cluster summary.",
            ));
        }
        Ok(Self { group, features })
    }

    #[must_use] pub const fn group(&self) -> DependenceGroupRef { self.group }
    #[must_use] pub fn features(&self) -> &[f64] { &self.features }
}

/// Exact 1D Wasserstein-1 (Earth Mover's Distance) between two finite non-empty 1D empirical measures
/// of arbitrary (equal or unequal) sample sizes via exact quantile-function integration.
pub fn w1_1d(p: &[f64], q: &[f64]) -> Result<f64> {
    if p.is_empty() || q.is_empty() || !p.iter().all(|x| x.is_finite()) || !q.iter().all(|x| x.is_finite()) {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            "1D Wasserstein-1 inputs must be non-empty finite slices",
            "Provide non-empty finite scalar samples for both distributions.",
        ));
    }
    let mut ps = p.to_vec();
    let mut qs = q.to_vec();
    ps.sort_by(f64::total_cmp);
    qs.sort_by(f64::total_cmp);
    let (n, m) = (ps.len(), qs.len());
    if n == m {
        let sum: f64 = ps.iter().zip(&qs).map(|(a, b)| (a - b).abs()).sum();
        return Ok(sum / (n as f64));
    }
    // Exact piecewise-constant quantile sweep over u in [0, 1] using exact integer cross-products
    let (mut i, mut j) = (0usize, 0usize);
    let mut u_cur = 0.0f64;
    let mut area = 0.0f64;
    let nf = n as f64;
    let mf = m as f64;
    while i < n && j < m {
        let lhs = (i + 1) * m;
        let rhs = (j + 1) * n;
        let u_next = if lhs <= rhs {
            ((i + 1) as f64) / nf
        } else {
            ((j + 1) as f64) / mf
        };
        area += (u_next - u_cur) * (ps[i] - qs[j]).abs();
        u_cur = u_next;
        if lhs < rhs {
            i += 1;
        } else if rhs < lhs {
            j += 1;
        } else {
            i += 1;
            j += 1;
        }
    }
    Ok(area)
}

/// Exact 1D Kantorovich-Rubinstein Lipschitz shift upper bound:
/// `|E_Q[l(y_hat)] - E_P[l(y_hat)]| <= L * W_1_1D(P, Q)`.
pub fn kantorovich_rubinstein_1d_bound(p_yhat: &[f64], q_yhat: &[f64], lipschitz_l: f64) -> Result<f64> {
    if !lipschitz_l.is_finite() || lipschitz_l < 0.0 {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            format!("Lipschitz constant {lipschitz_l} must be finite and non-negative"),
            "Supply a finite non-negative Lipschitz constant L >= 0.",
        ));
    }
    Ok(lipschitz_l * w1_1d(p_yhat, q_yhat)?)
}

fn uniform_open_01(seed: &[u8], counter: u64) -> f64 {
    let mut buf = Vec::with_capacity(seed.len() + 8);
    buf.extend_from_slice(seed);
    buf.extend_from_slice(&counter.to_le_bytes());
    let h = fs_blake3::hash_domain(PROJ_DOMAIN, &buf);
    let raw = u64::from_le_bytes(h.as_bytes()[0..8].try_into().expect("8 bytes"));
    let mant = raw >> 11; // 53 bits in [0, 2^53)
    ((mant as f64) + 0.5) * f64::from_bits(0x3CA0_0000_0000_0000) // * 2^-53 -> strictly in (0, 1)
}

/// Generate `k` deterministic cross-ISA unit projection vectors on `S^{dim-1}` via BLAKE3 + Box-Muller
/// using `fs_math::det::{ln, sin_cos, sqrt}` exclusively.
#[must_use]
pub fn seeded_unit_projections(dim: usize, k: usize, seed: &[u8]) -> Vec<Vec<f64>> {
    if dim == 0 || k == 0 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(k);
    let mut ctr = 0u64;
    for _ in 0..k {
        loop {
            let mut v = Vec::with_capacity(dim);
            let mut norm_sq = 0.0f64;
            while v.len() < dim {
                let u1 = uniform_open_01(seed, ctr);
                let u2 = uniform_open_01(seed, ctr + 1);
                ctr += 2;
                let r = fs_math::det::sqrt(-2.0 * fs_math::det::ln(u1));
                let (s, c) = fs_math::det::sin_cos(2.0 * std::f64::consts::PI * u2);
                let g0 = r * c;
                v.push(g0);
                norm_sq += g0 * g0;
                if v.len() < dim {
                    let g1 = r * s;
                    v.push(g1);
                    norm_sq += g1 * g1;
                }
            }
            if norm_sq > 1e-24 {
                let inv = 1.0 / fs_math::det::sqrt(norm_sq);
                for x in &mut v {
                    *x *= inv;
                }
                out.push(v);
                break;
            }
        }
    }
    out
}

/// Multivariate Sliced Wasserstein-1 over explicit unit projections `projections` (`SW_1(P, Q) <= W_1(P, Q)`).
pub fn sliced_w1_points(p: &[Vec<f64>], q: &[Vec<f64>], projections: &[Vec<f64>]) -> Result<f64> {
    if p.is_empty() || q.is_empty() || projections.is_empty() {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            "sliced_w1 requires non-empty point sets and projections",
            "Supply non-empty point sets and at least one unit projection.",
        ));
    }
    let dim = p[0].len();
    if dim == 0
        || !p.iter().all(|v| v.len() == dim && v.iter().all(|x| x.is_finite()))
        || !q.iter().all(|v| v.len() == dim && v.iter().all(|x| x.is_finite()))
        || !projections.iter().all(|u| u.len() == dim && u.iter().all(|x| x.is_finite()))
    {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            "mismatched dimension or non-finite coordinate in sliced_w1",
            "Align feature and projection dimensions with finite f64 coordinates.",
        ));
    }
    let mut total = 0.0f64;
    let mut proj_p = Vec::with_capacity(p.len());
    let mut proj_q = Vec::with_capacity(q.len());
    for theta in projections {
        proj_p.clear();
        for x in p {
            proj_p.push(x.iter().zip(theta).map(|(a, b)| a * b).sum());
        }
        proj_q.clear();
        for y in q {
            proj_q.push(y.iter().zip(theta).map(|(a, b)| a * b).sum());
        }
        total += w1_1d(&proj_p, &proj_q)?;
    }
    Ok(total / (projections.len() as f64))
}

/// Certified cluster-level covariate-shift diagnostic summary (`SW_1 <= W_1`).
#[derive(Clone, Debug, PartialEq)]
pub struct ShiftSummary {
    sliced_w1: f64,
    threshold: f64,
    projections: usize,
    ref_clusters: usize,
    target_clusters: usize,
}

impl ShiftSummary {
    #[must_use] pub const fn sliced_w1(&self) -> f64 { self.sliced_w1 }
    #[must_use] pub const fn threshold(&self) -> f64 { self.threshold }
    #[must_use] pub const fn projections(&self) -> usize { self.projections }
    #[must_use] pub const fn ref_clusters(&self) -> usize { self.ref_clusters }
    #[must_use] pub const fn target_clusters(&self) -> usize { self.target_clusters }
}

fn check_unique_clusters(points: &[ClusterPoint], label: &str) -> Result<usize> {
    let mut seen = BTreeSet::new();
    for pt in points {
        if !seen.insert(pt.group) {
            return Err(Refusal::new(
                RefusalCode::Pseudoreplication,
                format!("duplicate DependenceGroupRef `{}` in {label} cluster set", pt.group.display()),
                "Aggregate replicates to one summary per independent DependenceGroupRef (BD-555).",
            ));
        }
    }
    if seen.len() < MIN_CLUSTERS {
        return Err(Refusal::new(
            RefusalCode::InsufficientClusters,
            format!("{label} has {} distinct dependence clusters (< minimum {MIN_CLUSTERS})", seen.len()),
            "Acquire at least 8 independent dependence clusters before certifying scaffold shift.",
        ));
    }
    Ok(seen.len())
}

/// Certify multivariate covariate shift on dependence-cluster summaries using `K = 64` seeded
/// projections. Rejects duplicate clusters (`FCHEM-GYM-PSEUDOREPLICATION`), `< 8` clusters
/// (`FCHEM-CLM-INSUFFICIENT-CLUSTERS`), and certified `SW_1 > max_sw1` (`FCHEM-CLM-OUT-OF-REGIME`).
pub fn certify_covariate_shift(
    reference: &[ClusterPoint],
    target: &[ClusterPoint],
    max_sw1: f64,
    seed: &[u8],
) -> Result<ShiftSummary> {
    if !max_sw1.is_finite() || max_sw1 < 0.0 {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            format!("shift threshold {max_sw1} must be finite and non-negative"),
            "Declare a finite non-negative Sliced-W1 regime threshold.",
        ));
    }
    let ref_n = check_unique_clusters(reference, "reference")?;
    let tgt_n = check_unique_clusters(target, "target")?;
    let dim = reference[0].features.len();
    let projs = seeded_unit_projections(dim, DEFAULT_PROJECTIONS, seed);
    let p_vecs: Vec<Vec<f64>> = reference.iter().map(|c| c.features.clone()).collect();
    let q_vecs: Vec<Vec<f64>> = target.iter().map(|c| c.features.clone()).collect();
    let sw1 = sliced_w1_points(&p_vecs, &q_vecs, &projs)?;
    if sw1 > max_sw1 {
        return Err(Refusal::new(
            RefusalCode::OutOfRegime,
            format!(
                "certified multivariate Sliced-W1 lower bound {sw1:.6} > threshold {max_sw1:.6} (implies W_1 > threshold)"
            ),
            "Target scaffold lies outside the calibrated covariate regime; acquire in-family anchor measurements.",
        ));
    }
    Ok(ShiftSummary {
        sliced_w1: sw1,
        threshold: max_sw1,
        projections: DEFAULT_PROJECTIONS,
        ref_clusters: ref_n,
        target_clusters: tgt_n,
    })
}

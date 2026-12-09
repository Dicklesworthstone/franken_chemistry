//! Pure-Rust, zero-FFI conservative `AIMNet2-rxn` (MIT) forward + exact reverse-mode
//! analytic force (`F_I = -∂E/∂R_I`) engine (`FW-55.02`).
//!
//! Architecture matches `isayevlab/aimnetcentral` `AIMNet2` (`aimnet2-rxn`, `ensemble_0.safetensors`):
//! - Supported elements strictly `Z ∈ {1 (H), 6 (C), 7 (N), 8 (O)}`, neutral (`Q = 0`), closed-shell.
//! - `nfeature = 16`, `nshifts_s = 16`, `d2features = true`, `ncomb_v = 12`, `aim_size = 256`.
//! - Three message-passing MLPs with exact `erf` GELU (`mlps.0`: `last_linear = true`;
//!   `mlps.1` and `mlps.2`: `last_linear = false` trailing GELU per `aimnet/models/aimnet2.py`).
//! - Charge conservation update (`_update_q`) splitting `[_q (1), _f (1), delta_a (256)]`.
//! - `energy_mlp` (`256 -> 128 -> 128 -> 1`, `last_linear = true`) + `atomic_shift[Z]`.
//! - `coulomb_mode = "sr_embedded"`: subtracts smooth `exp`-envelope `SRCoulomb` (`rc = 4.6 A`)
//!   and adds external `LRCoulomb` (exact `1/d` for open boundary, or Fennell–Gezelter Damped
//!   Shifted Force `DSF` for orthorhombic PBC with strict `L >= 2 * r_cut` enforcement).
//! - Deterministic `std::thread::scope` parallelism writing strictly disjoint indexed output
//!   slots so `1`-thread and `N`-thread evaluations are **bitwise identical**.

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_2_SQRT_PI, PI};
use std::path::{Path, PathBuf};

use fsci_special::error::{erf_scalar, erfc_scalar};

use crate::neighbor::{NeighborList, build_neighbor_list};
use crate::potential::{
    BOHR_TO_ANG, ClaimClass, ConservativePotential, EV_PER_ANG_TO_HA_PER_BOHR, EV_TO_HARTREE,
    HARTREE_TO_EV, PROVENANCE_TAG, PotentialError,
};
use crate::safetensors::{DType, SafeTensorsFile};

/// Audited BLAKE3 digest of out-of-git `cache/upstream/mlip/aimnet2-rxn/ensemble_0.safetensors`
/// (`FW-55.01`).
pub const AIMNET2_RXN_0_BLAKE3: &str =
    "b3:a3d4db4e787f73d65067be0776692022601e1808af6d509f11cbc52cf694480b";

/// Strictly supported atomic numbers for `aimnet2-rxn` (`H, C, N, O`).
pub const AIMNET2_RXN_SUPPORTED_Z: [u8; 4] = [1, 6, 7, 8];

/// `0.5 * Hartree * Bohr` in `eV * Angstrom` (matching `aimnet/constants.py`).
const COULOMB_FACTOR: f64 = 0.5 * HARTREE_TO_EV * BOHR_TO_ANG;

/// `1 / sqrt(2 * pi)` for exact GELU derivative.
const INV_SQRT_2PI: f64 = 0.398_942_280_401_432_7;

/// Epsilon in charge conservation normalization `sum(_f^2) + 1e-6`.
const CHARGE_NORM_EPS: f64 = 1.0e-6;

const N_FEAT: usize = 16;
const N_SHIFTS: usize = 16;
const N_COMB_V: usize = 12;
const AIM_SIZE: usize = N_FEAT * N_SHIFTS; // 256
const CONV_A_OUT: usize = AIM_SIZE + N_FEAT * N_COMB_V; // 256 + 192 = 448
const CONV_Q_OUT: usize = N_SHIFTS + N_COMB_V; // 16 + 12 = 28
const PASS0_IN: usize = AIM_SIZE + CONV_A_OUT; // 704
const PASS12_IN: usize = AIM_SIZE + CONV_A_OUT + 1 + CONV_Q_OUT; // 733

/// Boundary condition mode for `AimNet2Model` evaluation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BoundaryMode {
    /// Isolated open-boundary cluster with exact all-pairs `1/d` long-range Coulomb.
    Open,
    /// Orthorhombic periodic cell `[lx, ly, lz]` (Angstrom) with Fennell–Gezelter Damped
    /// Shifted Force (`DSF`) long-range electrostatics. Requires `L_d >= 2 * max(rc_aev, rc_dsf)`.
    PeriodicDsf {
        cell_ang: [f64; 3],
        rc_dsf_ang: f64,
        alpha_per_ang: f64,
    },
}

/// Detailed single-model evaluation result in native model units (`eV`, `eV / Angstrom`, `e`).
#[derive(Clone, Debug)]
pub struct AimNet2Output {
    pub claim_class: ClaimClass,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub weights_blake3: String,
    pub energy_ev: f64,
    pub forces_ev_per_ang: Vec<[f64; 3]>,
    pub charges_e: Vec<f64>,
    pub atomic_energies_ev: Vec<f64>,
    pub e_sr_coulomb_ev: f64,
    pub e_lr_coulomb_ev: f64,
}

/// Ensemble evaluation result with mean and population standard deviation for OOD triage.
#[derive(Clone, Debug)]
pub struct EnsembleOutput {
    pub claim_class: ClaimClass,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub n_members: usize,
    pub energy_mean_ev: f64,
    pub energy_std_ev: f64,
    pub forces_mean_ev_per_ang: Vec<[f64; 3]>,
    pub force_max_std_ev_per_ang: f64,
    pub charges_mean_e: Vec<f64>,
}

/// Dense linear layer `y = x W^T + b` storing `W` in row-major `[out_dim, in_dim]`.
#[derive(Clone, Debug)]
struct LinearLayer {
    in_dim: usize,
    out_dim: usize,
    weight: Vec<f64>,
    bias: Vec<f64>,
}

/// Multi-layer perceptron with exact `erf` GELU activations.
#[derive(Clone, Debug)]
struct Mlp {
    layers: Vec<LinearLayer>,
    last_linear: bool,
}

struct MlpCache {
    /// Post-linear pre-activation buffers for each layer (`[n_atoms * out_dim]`).
    pre_acts: Vec<Vec<f64>>,
}

/// Pure-Rust `AIMNet2-rxn` conservative MLIP model.
#[derive(Clone, Debug)]
pub struct AimNet2Model {
    weights_blake3: String,
    rc_s: f64,
    eta_s: f64,
    shifts_s: [f64; N_SHIFTS],
    rc_sr: f64,
    /// Active element embeddings for `Z ∈ {1, 6, 7, 8}` stored indexed by `species_slot(z)`.
    afv_active: [[f64; AIM_SIZE]; 4],
    /// Active atomic reference energy shifts (eV) for `Z ∈ {1, 6, 7, 8}`.
    atomic_shifts: [f64; 4],
    /// `conv_a.agh` `[16, 16, 12]` row-major.
    conv_a_agh: Vec<f64>,
    /// `conv_q.agh` `[1, 16, 12]` row-major.
    conv_q_agh: Vec<f64>,
    mlp0: Mlp,
    mlp1: Mlp,
    mlp2: Mlp,
    energy_mlp: Mlp,
    n_threads: usize,
    boundary: BoundaryMode,
}

/// Default repo-relative path to `cache/upstream/mlip/aimnet2-rxn/ensemble_0.safetensors`
/// resolved from `CARGO_MANIFEST_DIR` (`probes/r005-mlip-scout`).
#[must_use]
pub fn aimnet2_rxn_default_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../cache/upstream/mlip/aimnet2-rxn/ensemble_0.safetensors")
}

#[inline]
fn species_slot(z: u8) -> Option<usize> {
    match z {
        1 => Some(0),
        6 => Some(1),
        7 => Some(2),
        8 => Some(3),
        _ => None,
    }
}

#[inline]
fn gelu_val_and_deriv(x: f64) -> (f64, f64) {
    let cdf = 0.5 * (1.0 + erf_scalar(x * FRAC_1_SQRT_2));
    let pdf = INV_SQRT_2PI * (-0.5 * x * x).exp();
    (x * cdf, cdf + x * pdf)
}

#[inline]
fn gelu_val(x: f64) -> f64 {
    0.5 * x * (1.0 + erf_scalar(x * FRAC_1_SQRT_2))
}

#[inline]
fn gelu_deriv(x: f64) -> f64 {
    let cdf = 0.5 * (1.0 + erf_scalar(x * FRAC_1_SQRT_2));
    let pdf = INV_SQRT_2PI * (-0.5 * x * x).exp();
    cdf + x * pdf
}

/// Execute `f(chunk_start, chunk_slice)` deterministically across disjoint row chunks of `out`.
fn parallel_row_chunks<T, F>(out: &mut [T], row_stride: usize, n_threads: usize, f: F)
where
    T: Send,
    F: Fn(usize, &mut [T]) + Sync,
{
    if out.is_empty() || row_stride == 0 {
        return;
    }
    let n_rows = out.len() / row_stride;
    let threads = n_threads.clamp(1, n_rows);
    if threads <= 1 {
        f(0, out);
        return;
    }
    let rows_per_chunk = n_rows.div_ceil(threads);
    let elems_per_chunk = rows_per_chunk * row_stride;
    std::thread::scope(|scope| {
        let mut row_start = 0usize;
        for chunk in out.chunks_mut(elems_per_chunk) {
            let chunk_rows = chunk.len() / row_stride;
            let start = row_start;
            let f_ref = &f;
            scope.spawn(move || f_ref(start, chunk));
            row_start += chunk_rows;
        }
    });
}

impl LinearLayer {
    fn load(
        st: &SafeTensorsFile,
        prefix: &str,
        in_dim: usize,
        out_dim: usize,
    ) -> Result<Self, PotentialError> {
        let weight = st.read_f64_tensor(
            &format!("{prefix}.weight"),
            &[out_dim, in_dim],
            Some(DType::F32),
            true,
        )?;
        let bias =
            st.read_f64_tensor(&format!("{prefix}.bias"), &[out_dim], Some(DType::F32), true)?;
        Ok(Self {
            in_dim,
            out_dim,
            weight,
            bias,
        })
    }

    fn forward_batch(&self, x: &[f64], n: usize, n_threads: usize) -> Vec<f64> {
        let mut out = vec![0.0_f64; n * self.out_dim];
        let in_d = self.in_dim;
        let out_d = self.out_dim;
        let w = &self.weight;
        let b = &self.bias;
        parallel_row_chunks(&mut out, out_d, n_threads, |row0, chunk| {
            let nrows = chunk.len() / out_d;
            for r in 0..nrows {
                let xr = &x[(row0 + r) * in_d..(row0 + r + 1) * in_d];
                let yr = &mut chunk[r * out_d..(r + 1) * out_d];
                for o in 0..out_d {
                    let wo = &w[o * in_d..(o + 1) * in_d];
                    let mut acc = b[o];
                    for (&wik, &xrk) in wo.iter().zip(xr.iter()) {
                        acc += wik * xrk;
                    }
                    yr[o] = acc;
                }
            }
        });
        out
    }

    fn backward_batch(&self, dy: &[f64], n: usize, n_threads: usize) -> Vec<f64> {
        let mut dx = vec![0.0_f64; n * self.in_dim];
        let in_d = self.in_dim;
        let out_d = self.out_dim;
        let w = &self.weight;
        parallel_row_chunks(&mut dx, in_d, n_threads, |row0, chunk| {
            let nrows = chunk.len() / in_d;
            for r in 0..nrows {
                let dyr = &dy[(row0 + r) * out_d..(row0 + r + 1) * out_d];
                let dxr = &mut chunk[r * in_d..(r + 1) * in_d];
                for o in 0..out_d {
                    let g = dyr[o];
                    if g != 0.0 {
                        let wo = &w[o * in_d..(o + 1) * in_d];
                        for (dst, &wik) in dxr.iter_mut().zip(wo.iter()) {
                            *dst += g * wik;
                        }
                    }
                }
            }
        });
        dx
    }
}

impl Mlp {
    fn load(
        st: &SafeTensorsFile,
        prefix: &str,
        dims: &[usize],
        last_linear: bool,
    ) -> Result<Self, PotentialError> {
        let mut layers = Vec::with_capacity(dims.len().saturating_sub(1));
        for (idx, win) in dims.windows(2).enumerate() {
            layers.push(LinearLayer::load(
                st,
                &format!("{prefix}.{}", 2 * idx),
                win[0],
                win[1],
            )?);
        }
        Ok(Self {
            layers,
            last_linear,
        })
    }

    fn forward_with_cache(&self, x: &[f64], n: usize, n_threads: usize) -> (Vec<f64>, MlpCache) {
        let nl = self.layers.len();
        let mut pre_acts = Vec::with_capacity(nl);
        let mut cur_owned: Option<Vec<f64>> = None;

        for (k, layer) in self.layers.iter().enumerate() {
            let inp: &[f64] = match cur_owned.as_deref() {
                Some(v) => v,
                None => x,
            };
            let pre = layer.forward_batch(inp, n, n_threads);
            let apply_act = (k + 1 < nl) || !self.last_linear;
            let post = if apply_act {
                let mut p = vec![0.0_f64; pre.len()];
                parallel_row_chunks(&mut p, layer.out_dim, n_threads, |row0, chunk| {
                    let off = row0 * layer.out_dim;
                    let clen = chunk.len();
                    for (dst, &src) in chunk.iter_mut().zip(pre[off..off + clen].iter()) {
                        *dst = gelu_val(src);
                    }
                });
                p
            } else {
                pre.clone()
            };
            pre_acts.push(pre);
            cur_owned = Some(post);
        }
        (cur_owned.unwrap_or_default(), MlpCache { pre_acts })
    }

    fn backward(
        &self,
        dout: &[f64],
        cache: &MlpCache,
        n: usize,
        n_threads: usize,
    ) -> Vec<f64> {
        let nl = self.layers.len();
        let mut grad = dout.to_vec();
        for k in (0..nl).rev() {
            let layer = &self.layers[k];
            let apply_act = (k + 1 < nl) || !self.last_linear;
            if apply_act {
                let pre = &cache.pre_acts[k];
                parallel_row_chunks(&mut grad, layer.out_dim, n_threads, |row0, chunk| {
                    let off = row0 * layer.out_dim;
                    let clen = chunk.len();
                    for (g, &pv) in chunk.iter_mut().zip(pre[off..off + clen].iter()) {
                        *g *= gelu_deriv(pv);
                    }
                });
            }
            grad = layer.backward_batch(&grad, n, n_threads);
        }
        grad
    }
}

/// Forward pass of `ConvSV` returning `(concat_out, saved_proj)` for exact reverse-mode AD.
///
/// - When `d2features == true`: `feat` is `[N, M, G]` (`M = 16, G = 16`), output is `[N, M*(G+H)]`.
/// - When `d2features == false`: `feat` is `[N, M]` (`M = 1`), output is `[N, M*(G+H)]`.
fn conv_sv_forward(
    feat: &[f64],
    nl: &NeighborList,
    gs: &[f64],
    gv: &[f64],
    agh: &[f64],
    d2features: bool,
    n_threads: usize,
) -> (Vec<f64>, Vec<f64>) {
    let m_dim = agh.len() / (N_SHIFTS * N_COMB_V);
    let n = nl.n_atoms;
    let s_dim = m_dim * N_SHIFTS;
    let v_dim = m_dim * N_COMB_V;
    let out_dim = s_dim + v_dim;
    let proj_stride = m_dim * N_COMB_V * 3;

    let mut out = vec![0.0_f64; n * out_dim];
    let mut proj = vec![0.0_f64; n * proj_stride];

    // Pack into per-atom parallel work using raw slice splitting via parallel_row_chunks on `proj`,
    // then fill `out` deterministically from `avf_s` and `proj`.
    let mut out_s = vec![0.0_f64; n * s_dim];
    parallel_row_chunks(&mut out_s, s_dim, n_threads, |row0, chunk| {
        let nrows = chunk.len() / s_dim;
        for r in 0..nrows {
            let i = row0 + r;
            let dst = &mut chunk[r * s_dim..(r + 1) * s_dim];
            let e_start = nl.offsets[i];
            let e_end = nl.offsets[i + 1];
            for e in e_start..e_end {
                let j = nl.entries[e].j;
                let gse = &gs[e * N_SHIFTS..(e + 1) * N_SHIFTS];
                if d2features {
                    let fj = &feat[j * s_dim..(j + 1) * s_dim];
                    for m in 0..m_dim {
                        let base = m * N_SHIFTS;
                        for g in 0..N_SHIFTS {
                            dst[base + g] += fj[base + g] * gse[g];
                        }
                    }
                } else {
                    for m in 0..m_dim {
                        let fjm = feat[j * m_dim + m];
                        let base = m * N_SHIFTS;
                        for g in 0..N_SHIFTS {
                            dst[base + g] += fjm * gse[g];
                        }
                    }
                }
            }
        }
    });

    parallel_row_chunks(&mut proj, proj_stride, n_threads, |row0, chunk| {
        let nrows = chunk.len() / proj_stride;
        let mut avf_v = vec![0.0_f64; m_dim * N_SHIFTS * 3];
        for r in 0..nrows {
            let i = row0 + r;
            avf_v.fill(0.0);
            let e_start = nl.offsets[i];
            let e_end = nl.offsets[i + 1];
            for e in e_start..e_end {
                let j = nl.entries[e].j;
                let gve = &gv[e * N_SHIFTS * 3..(e + 1) * N_SHIFTS * 3];
                if d2features {
                    let fj = &feat[j * s_dim..(j + 1) * s_dim];
                    for m in 0..m_dim {
                        let fbase = m * N_SHIFTS;
                        let vbase = m * N_SHIFTS * 3;
                        for g in 0..N_SHIFTS {
                            let val = fj[fbase + g];
                            let g3 = g * 3;
                            avf_v[vbase + g3] += val * gve[g3];
                            avf_v[vbase + g3 + 1] += val * gve[g3 + 1];
                            avf_v[vbase + g3 + 2] += val * gve[g3 + 2];
                        }
                    }
                } else {
                    for m in 0..m_dim {
                        let val = feat[j * m_dim + m];
                        let vbase = m * N_SHIFTS * 3;
                        for g in 0..N_SHIFTS {
                            let g3 = g * 3;
                            avf_v[vbase + g3] += val * gve[g3];
                            avf_v[vbase + g3 + 1] += val * gve[g3 + 1];
                            avf_v[vbase + g3 + 2] += val * gve[g3 + 2];
                        }
                    }
                }
            }
            let pr = &mut chunk[r * proj_stride..(r + 1) * proj_stride];
            for m in 0..m_dim {
                let vbase = m * N_SHIFTS * 3;
                let abase = m * N_SHIFTS * N_COMB_V;
                let pbase = m * N_COMB_V * 3;
                for g in 0..N_SHIFTS {
                    let vx = avf_v[vbase + g * 3];
                    let vy = avf_v[vbase + g * 3 + 1];
                    let vz = avf_v[vbase + g * 3 + 2];
                    let ag = &agh[abase + g * N_COMB_V..abase + (g + 1) * N_COMB_V];
                    for (h, &w) in ag.iter().enumerate() {
                        let p3 = pbase + h * 3;
                        pr[p3] += w * vx;
                        pr[p3 + 1] += w * vy;
                        pr[p3 + 2] += w * vz;
                    }
                }
            }
        }
    });

    parallel_row_chunks(&mut out, out_dim, n_threads, |row0, chunk| {
        let nrows = chunk.len() / out_dim;
        for r in 0..nrows {
            let i = row0 + r;
            let dst = &mut chunk[r * out_dim..(r + 1) * out_dim];
            dst[..s_dim].copy_from_slice(&out_s[i * s_dim..(i + 1) * s_dim]);
            let pr = &proj[i * proj_stride..(i + 1) * proj_stride];
            for mh in 0..v_dim {
                let px = pr[mh * 3];
                let py = pr[mh * 3 + 1];
                let pz = pr[mh * 3 + 2];
                dst[s_dim + mh] = px * px + py * py + pz * pz;
            }
        }
    });

    (out, proj)
}

struct ConvSvInputs<'a> {
    dout: &'a [f64],
    feat: &'a [f64],
    proj: &'a [f64],
    nl: &'a NeighborList,
    gs: &'a [f64],
    gv: &'a [f64],
    agh: &'a [f64],
    m_dim: usize,
    d2features: bool,
    n_threads: usize,
}

/// Exact deterministic reverse-mode adjoint of `ConvSV`.
///
/// Uses neighbor-list symmetry (`gs[k->j] == gs[j->k]`, `gv[k->j] == -gv[j->k]`) so `d_feat[j]`
/// is gathered per atom `j` with zero atomics and bitwise `1t == 8t` determinism.
fn conv_sv_backward(
    inp: &ConvSvInputs<'_>,
    d_feat: &mut [f64],
    d_gs: &mut [f64],
    d_gv: &mut [f64],
) {
    let n = inp.nl.n_atoms;
    let m_dim = inp.m_dim;
    let s_dim = m_dim * N_SHIFTS;
    let v_dim = m_dim * N_COMB_V;
    let out_dim = s_dim + v_dim;
    let proj_stride = v_dim * 3;
    let avf_v_stride = s_dim * 3;

    // Step 1: per-atom d_avf_v[i, m, g, d] = sum_h agh[m, g, h] * (2 * d_out_v[i, m, h] * proj[i, m, h, d]).
    let mut d_avf_v = vec![0.0_f64; n * avf_v_stride];
    parallel_row_chunks(&mut d_avf_v, avf_v_stride, inp.n_threads, |row0, chunk| {
        let nrows = chunk.len() / avf_v_stride;
        for r in 0..nrows {
            let i = row0 + r;
            let dv_out = &inp.dout[i * out_dim + s_dim..(i + 1) * out_dim];
            let pr = &inp.proj[i * proj_stride..(i + 1) * proj_stride];
            let dst = &mut chunk[r * avf_v_stride..(r + 1) * avf_v_stride];
            for m in 0..m_dim {
                let abase = m * N_SHIFTS * N_COMB_V;
                let hbase = m * N_COMB_V;
                let vbase = m * N_SHIFTS * 3;
                for g in 0..N_SHIFTS {
                    let ag = &inp.agh[abase + g * N_COMB_V..abase + (g + 1) * N_COMB_V];
                    let mut gx = 0.0_f64;
                    let mut gy = 0.0_f64;
                    let mut gz = 0.0_f64;
                    for h in 0..N_COMB_V {
                        let scale = 2.0 * dv_out[hbase + h] * ag[h];
                        let p3 = (hbase + h) * 3;
                        gx += scale * pr[p3];
                        gy += scale * pr[p3 + 1];
                        gz += scale * pr[p3 + 2];
                    }
                    let g3 = vbase + g * 3;
                    dst[g3] = gx;
                    dst[g3 + 1] = gy;
                    dst[g3 + 2] = gz;
                }
            }
        }
    });

    // Step 2: accumulate edge gradients d_gs[e, g] and d_gv[e, g, d] (disjoint per edge e).
    let n_edges = inp.nl.entries.len();
    let mut edge_owner = vec![0usize; n_edges];
    for i in 0..n {
        edge_owner[inp.nl.offsets[i]..inp.nl.offsets[i + 1]].fill(i);
    }
    parallel_row_chunks(d_gs, N_SHIFTS, inp.n_threads, |e0, chunk| {
        let ne = chunk.len() / N_SHIFTS;
        for k in 0..ne {
            let e = e0 + k;
            let i = edge_owner[e];
            let j = inp.nl.entries[e].j;
            let ds_i = &inp.dout[i * out_dim..i * out_dim + s_dim];
            let dst = &mut chunk[k * N_SHIFTS..(k + 1) * N_SHIFTS];
            if inp.d2features {
                let fj = &inp.feat[j * s_dim..(j + 1) * s_dim];
                for m in 0..m_dim {
                    let base = m * N_SHIFTS;
                    for g in 0..N_SHIFTS {
                        dst[g] += ds_i[base + g] * fj[base + g];
                    }
                }
            } else {
                for m in 0..m_dim {
                    let fjm = inp.feat[j * m_dim + m];
                    let base = m * N_SHIFTS;
                    for g in 0..N_SHIFTS {
                        dst[g] += ds_i[base + g] * fjm;
                    }
                }
            }
        }
    });
    parallel_row_chunks(d_gv, N_SHIFTS * 3, inp.n_threads, |e0, chunk| {
        let ne = chunk.len() / (N_SHIFTS * 3);
        for k in 0..ne {
            let e = e0 + k;
            let i = edge_owner[e];
            let j = inp.nl.entries[e].j;
            let dv_i = &d_avf_v[i * avf_v_stride..(i + 1) * avf_v_stride];
            let dst = &mut chunk[k * N_SHIFTS * 3..(k + 1) * N_SHIFTS * 3];
            if inp.d2features {
                let fj = &inp.feat[j * s_dim..(j + 1) * s_dim];
                for m in 0..m_dim {
                    let fbase = m * N_SHIFTS;
                    let vbase = m * N_SHIFTS * 3;
                    for g in 0..N_SHIFTS {
                        let val = fj[fbase + g];
                        let g3 = g * 3;
                        dst[g3] += dv_i[vbase + g3] * val;
                        dst[g3 + 1] += dv_i[vbase + g3 + 1] * val;
                        dst[g3 + 2] += dv_i[vbase + g3 + 2] * val;
                    }
                }
            } else {
                for m in 0..m_dim {
                    let val = inp.feat[j * m_dim + m];
                    let vbase = m * N_SHIFTS * 3;
                    for g in 0..N_SHIFTS {
                        let g3 = g * 3;
                        dst[g3] += dv_i[vbase + g3] * val;
                        dst[g3 + 1] += dv_i[vbase + g3 + 1] * val;
                        dst[g3 + 2] += dv_i[vbase + g3 + 2] * val;
                    }
                }
            }
        }
    });

    // Step 3: gather d_feat[j] over symmetric neighbor slice nl(j) (sorted ascending by k = i).
    let feat_stride = if inp.d2features { s_dim } else { m_dim };
    parallel_row_chunks(d_feat, feat_stride, inp.n_threads, |row0, chunk| {
        let nrows = chunk.len() / feat_stride;
        for r in 0..nrows {
            let j = row0 + r;
            let dst = &mut chunk[r * feat_stride..(r + 1) * feat_stride];
            for e in inp.nl.offsets[j]..inp.nl.offsets[j + 1] {
                let k = inp.nl.entries[e].j;
                let ds_k = &inp.dout[k * out_dim..k * out_dim + s_dim];
                let dv_k = &d_avf_v[k * avf_v_stride..(k + 1) * avf_v_stride];
                let gse = &inp.gs[e * N_SHIFTS..(e + 1) * N_SHIFTS];
                let gve = &inp.gv[e * N_SHIFTS * 3..(e + 1) * N_SHIFTS * 3];
                if inp.d2features {
                    for m in 0..m_dim {
                        let base = m * N_SHIFTS;
                        let vbase = m * N_SHIFTS * 3;
                        for g in 0..N_SHIFTS {
                            let g3 = g * 3;
                            let vdot = dv_k[vbase + g3] * gve[g3]
                                + dv_k[vbase + g3 + 1] * gve[g3 + 1]
                                + dv_k[vbase + g3 + 2] * gve[g3 + 2];
                            // Minus sign because gv[k->j] == -gv[j->k].
                            dst[base + g] += ds_k[base + g] * gse[g] - vdot;
                        }
                    }
                } else {
                    for (m, dm) in dst.iter_mut().enumerate().take(m_dim) {
                        let base = m * N_SHIFTS;
                        let vbase = m * N_SHIFTS * 3;
                        let mut acc = 0.0_f64;
                        for g in 0..N_SHIFTS {
                            let g3 = g * 3;
                            let vdot = dv_k[vbase + g3] * gve[g3]
                                + dv_k[vbase + g3 + 1] * gve[g3 + 1]
                                + dv_k[vbase + g3 + 2] * gve[g3 + 2];
                            acc += ds_k[base + g] * gse[g] - vdot;
                        }
                        *dm += acc;
                    }
                }
            }
        }
    });
}

struct UpdateQCache {
    f_raw: Vec<f64>,
    weights: Vec<f64>,
    f_sum: f64,
    q_err: f64,
}

fn update_q_forward(
    raw: &[f64],
    q_prev: Option<&[f64]>,
    n: usize,
    total_charge: f64,
) -> (Vec<f64>, Vec<f64>, UpdateQCache) {
    // Split order per aimnet/models/aimnet2.py: [_q (1), _f (1), delta_a (256)].
    let stride = 2 + AIM_SIZE;
    let mut q_pre = vec![0.0_f64; n];
    let mut f_raw = vec![0.0_f64; n];
    let mut f_u = vec![0.0_f64; n];
    let mut delta_a = vec![0.0_f64; n * AIM_SIZE];
    let mut q_sum = 0.0_f64;
    let mut f_sum = CHARGE_NORM_EPS;
    for i in 0..n {
        let row = &raw[i * stride..(i + 1) * stride];
        let qp = match q_prev {
            Some(prev) => prev[i] + row[0],
            None => row[0],
        };
        q_pre[i] = qp;
        q_sum += qp;
        f_raw[i] = row[1];
        let fu = row[1] * row[1];
        f_u[i] = fu;
        f_sum += fu;
        delta_a[i * AIM_SIZE..(i + 1) * AIM_SIZE].copy_from_slice(&row[2..]);
    }
    let q_err = total_charge - q_sum;
    let inv_f_sum = 1.0 / f_sum;
    let mut weights = vec![0.0_f64; n];
    let mut q_new = vec![0.0_f64; n];
    for i in 0..n {
        let w = f_u[i] * inv_f_sum;
        weights[i] = w;
        q_new[i] = q_pre[i] + w * q_err;
    }
    (
        q_new,
        delta_a,
        UpdateQCache {
            f_raw,
            weights,
            f_sum,
            q_err,
        },
    )
}

fn update_q_backward(
    d_q_new: &[f64],
    d_delta_a: &[f64],
    cache: &UpdateQCache,
    mut d_q_prev: Option<&mut [f64]>,
) -> Vec<f64> {
    let n = d_q_new.len();
    let stride = 2 + AIM_SIZE;
    let mut dot_w = 0.0_f64;
    for i in 0..n {
        dot_w += d_q_new[i] * cache.weights[i];
    }
    let inv_f_sum = 1.0 / cache.f_sum;
    let mut d_raw = vec![0.0_f64; n * stride];
    for i in 0..n {
        let dq_pre = d_q_new[i] - dot_w;
        let df_u = cache.q_err * dq_pre * inv_f_sum;
        let df_raw = 2.0 * cache.f_raw[i] * df_u;
        let row = &mut d_raw[i * stride..(i + 1) * stride];
        row[0] = dq_pre;
        row[1] = df_raw;
        row[2..].copy_from_slice(&d_delta_a[i * AIM_SIZE..(i + 1) * AIM_SIZE]);
        if let Some(prev) = d_q_prev.as_deref_mut() {
            prev[i] += dq_pre;
        }
    }
    d_raw
}

#[inline]
fn exp_envelope_val_and_deriv_over_d(d: f64, rc_sr: f64) -> (f64, f64) {
    // Returns (fc_exp(d) / d, d(fc_exp(d) / d)/dd) for 0 < d < rc_sr.
    if d >= rc_sr {
        return (0.0, 0.0);
    }
    let x = d / rc_sr;
    let t = (1.0 - x * x).max(1.0e-12);
    let fc = (1.0 - 1.0 / t).exp();
    let inv_d = 1.0 / d;
    let val = fc * inv_d;
    let deriv = if 1.0 - x * x > 1.0e-12 {
        -fc * (inv_d * inv_d + 2.0 / (rc_sr * rc_sr * t * t))
    } else {
        -fc * inv_d * inv_d
    };
    (val, deriv)
}

impl AimNet2Model {
    /// Load `aimnet2-rxn` weights from `path`, verifying exact BLAKE3 digest **before** parsing.
    pub fn load_verified(path: &Path, expected_blake3: &str) -> Result<Self, PotentialError> {
        let st = SafeTensorsFile::load_verified(path, expected_blake3)?;
        Self::from_safetensors(&st)
    }

    /// Load default out-of-git `ensemble_0.safetensors` with pinned `AIMNET2_RXN_0_BLAKE3`.
    pub fn load_default() -> Result<Self, PotentialError> {
        Self::load_verified(&aimnet2_rxn_default_path(), AIMNET2_RXN_0_BLAKE3)
    }

    /// Construct from an already BLAKE3-verified [`SafeTensorsFile`].
    pub fn from_safetensors(st: &SafeTensorsFile) -> Result<Self, PotentialError> {
        let rc_s = st.read_f64_scalar("aev.rc_s", Some(DType::F32))?;
        let rc_v = st.read_f64_scalar("aev.rc_v", Some(DType::F32))?;
        let eta_s = st.read_f64_scalar("aev.eta_s", Some(DType::F32))?;
        let eta_v = st.read_f64_scalar("aev.eta_v", Some(DType::F32))?;
        if (rc_s - rc_v).abs() > 1.0e-12 || (eta_s - eta_v).abs() > 1.0e-12 {
            return Err(PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!("unexpected distinct scalar/vector AEV params: rc=({rc_s},{rc_v}), eta=({eta_s},{eta_v})"),
                "Provide aimnet2-rxn weights with shared scalar/vector AEV parameters.",
            ));
        }
        let shifts_s_vec = st.read_f64_tensor("aev.shifts_s", &[N_SHIFTS], Some(DType::F32), true)?;
        let shifts_v_vec = st.read_f64_tensor("aev.shifts_v", &[N_SHIFTS], Some(DType::F32), true)?;
        let mut shifts_s = [0.0_f64; N_SHIFTS];
        for g in 0..N_SHIFTS {
            if (shifts_s_vec[g] - shifts_v_vec[g]).abs() > 1.0e-12 {
                return Err(PotentialError::new(
                    "FCHEM-RUNG-SOURCE-UNRESOLVED",
                    format!("shifts_s[{g}] != shifts_v[{g}]"),
                    "Provide aimnet2-rxn weights with shared radial shifts.",
                ));
            }
            shifts_s[g] = shifts_s_vec[g];
        }
        let rc_sr = st.read_f64_scalar("outputs.srcoulomb.rc", Some(DType::F32))?;
        if !rc_s.is_finite()
            || !rc_sr.is_finite()
            || !eta_s.is_finite()
            || rc_s <= 1.0e-6
            || rc_sr <= 1.0e-6
            || eta_s <= 0.0
        {
            return Err(PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!("non-positive AEV/SRCoulomb parameter: rc_s={rc_s}, rc_sr={rc_sr}, eta_s={eta_s}"),
                "Provide valid aimnet2-rxn weights.",
            ));
        }

        // `afv.weight` has NaN rows for unsupported species; validate finiteness strictly on H/C/N/O.
        let afv_raw = st.read_f64_tensor("afv.weight", &[64, AIM_SIZE], Some(DType::F32), false)?;
        let mut afv_active = [[0.0_f64; AIM_SIZE]; 4];
        for (slot, &z) in AIMNET2_RXN_SUPPORTED_Z.iter().enumerate() {
            let row = &afv_raw[(z as usize) * AIM_SIZE..(z as usize + 1) * AIM_SIZE];
            for (k, &v) in row.iter().enumerate() {
                if !v.is_finite() {
                    return Err(PotentialError::new(
                        "FCHEM-RUNG-SOURCE-UNRESOLVED",
                        format!("non-finite afv.weight entry for supported element Z={z} at [{k}]"),
                        "Verify weights artifact integrity.",
                    ));
                }
                afv_active[slot][k] = v;
            }
        }

        let shifts_raw = st.read_f64_tensor(
            "outputs.atomic_shift.shifts.weight",
            &[64, 1],
            Some(DType::F64),
            false,
        )?;
        let mut atomic_shifts = [0.0_f64; 4];
        for (slot, &z) in AIMNET2_RXN_SUPPORTED_Z.iter().enumerate() {
            let v = shifts_raw[z as usize];
            if !v.is_finite() {
                return Err(PotentialError::new(
                    "FCHEM-RUNG-SOURCE-UNRESOLVED",
                    format!("non-finite atomic_shift for supported element Z={z}"),
                    "Verify weights artifact integrity.",
                ));
            }
            atomic_shifts[slot] = v;
        }

        let conv_a_agh = st.read_f64_tensor(
            "conv_a.agh",
            &[N_FEAT, N_SHIFTS, N_COMB_V],
            Some(DType::F32),
            true,
        )?;
        let conv_q_agh =
            st.read_f64_tensor("conv_q.agh", &[1, N_SHIFTS, N_COMB_V], Some(DType::F32), true)?;

        // Exact `last_linear` flags from `isayevlab/aimnetcentral` `aimnet/models/aimnet2.py`:
        // mlps.0 uses `last_linear = true`; mlps.1 and mlps.2 apply trailing GELU (`false`).
        let mlp0 = Mlp::load(st, "mlps.0", &[PASS0_IN, 512, 380, 2 + AIM_SIZE], true)?;
        let mlp1 = Mlp::load(st, "mlps.1", &[PASS12_IN, 512, 380, 2 + AIM_SIZE], false)?;
        let mlp2 = Mlp::load(st, "mlps.2", &[PASS12_IN, 512, 380, 380, AIM_SIZE], false)?;
        let energy_mlp = Mlp::load(st, "outputs.energy_mlp.mlp", &[AIM_SIZE, 128, 128, 1], true)?;

        Ok(Self {
            weights_blake3: st.blake3().to_owned(),
            rc_s,
            eta_s,
            shifts_s,
            rc_sr,
            afv_active,
            atomic_shifts,
            conv_a_agh,
            conv_q_agh,
            mlp0,
            mlp1,
            mlp2,
            energy_mlp,
            n_threads: 1,
            boundary: BoundaryMode::Open,
        })
    }

    /// Return verified `"b3:..."` digest of the loaded weights file.
    #[must_use]
    pub fn weights_blake3(&self) -> &str {
        &self.weights_blake3
    }

    /// Return AEV radial cutoff radius in Angstrom (`5.0 A`).
    #[must_use]
    pub const fn r_cut_ang(&self) -> f64 {
        self.rc_s
    }

    /// Return embedded short-range Coulomb cutoff in Angstrom (`~4.6 A`).
    #[must_use]
    pub const fn r_cut_sr_ang(&self) -> f64 {
        self.rc_sr
    }

    /// Return configured deterministic worker thread count (`1..=8`).
    #[must_use]
    pub const fn n_threads(&self) -> usize {
        self.n_threads
    }

    /// Return a clone using `n_threads` deterministic worker threads (clamped to `1..=8` per RULE 1.1).
    #[must_use]
    pub fn with_threads(&self, n_threads: usize) -> Self {
        let mut c = self.clone();
        c.n_threads = n_threads.clamp(1, 8);
        c
    }

    /// Return a clone configured with the given [`BoundaryMode`].
    #[must_use]
    pub fn with_boundary(&self, boundary: BoundaryMode) -> Self {
        let mut c = self.clone();
        c.boundary = boundary;
        c
    }

    /// Return exact atomic reference shift `E_0(Z)` in eV, refusing unsupported `Z`.
    pub fn atomic_shift_ev(&self, z: u8) -> Result<f64, PotentialError> {
        let slot = species_slot(z).ok_or_else(|| {
            PotentialError::new(
                "FCHEM-RUNG-MLIP-OOD",
                format!(
                    "atomic number Z={z} is outside aimnet2-rxn supported species {AIMNET2_RXN_SUPPORTED_Z:?}"
                ),
                "Route systems containing elements outside {H, C, N, O} to direct DFT (r004-abinitio) or a broader cleared model.",
            )
        })?;
        Ok(self.atomic_shifts[slot])
    }

    /// Evaluate energy (eV), exact conservative forces `F = -∂E/∂R` (eV/Ang), and partial charges
    /// in Angstrom units, explicitly checking charge (`0`) and spin multiplicity (`1`) scope.
    pub fn eval_angstrom_with_state(
        &self,
        z: &[u8],
        coords_ang: &[[f64; 3]],
        total_charge: i32,
        spin_multiplicity: u8,
        boundary: BoundaryMode,
    ) -> Result<AimNet2Output, PotentialError> {
        if total_charge != 0 {
            return Err(PotentialError::new(
                "FCHEM-RUNG-MLIP-OOD",
                format!(
                    "non-zero net charge {total_charge} unsupported by aimnet2-rxn (supports_charged_systems = false)"
                ),
                "Route charged species to direct DFT (r004-abinitio) or a charge-enabled cleared model.",
            ));
        }
        if spin_multiplicity != 1 {
            return Err(PotentialError::new(
                "FCHEM-RUNG-MLIP-OOD",
                format!(
                    "open-shell spin multiplicity {spin_multiplicity} unsupported by closed-shell aimnet2-rxn"
                ),
                "Route open-shell radicals to unrestricted DFT (UKS in r004-abinitio).",
            ));
        }
        let total_electrons: i64 = z.iter().map(|&zi| i64::from(zi)).sum::<i64>()
            - i64::from(total_charge);
        if total_electrons < 0 || total_electrons % 2 != 0 {
            return Err(PotentialError::new(
                "FCHEM-RUNG-MLIP-OOD",
                format!(
                    "odd/invalid electron count {total_electrons} cannot form a closed-shell singlet (2S+1 = 1)"
                ),
                "Route odd-electron radicals to unrestricted DFT (UKS in r004-abinitio).",
            ));
        }
        if z.len() != coords_ang.len() {
            return Err(PotentialError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!(
                    "atom count mismatch: z.len()={} != coords.len()={}",
                    z.len(),
                    coords_ang.len()
                ),
                "Pass equal-length atomic number and coordinate slices.",
            ));
        }
        if z.is_empty() {
            return Err(PotentialError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                "empty molecular geometry (0 atoms)",
                "Supply at least one atom.",
            ));
        }
        let n = z.len();
        let mut slots = Vec::with_capacity(n);
        for (i, &zi) in z.iter().enumerate() {
            let slot = species_slot(zi).ok_or_else(|| {
                let sym = if (1..=118).contains(&zi) {
                    fchem_elements::ELEMENT_SYMBOLS[(zi - 1) as usize]
                } else {
                    "?"
                };
                PotentialError::new(
                    "FCHEM-RUNG-MLIP-OOD",
                    format!(
                        "atom {i} has unsupported element {sym} (Z={zi}); aimnet2-rxn supports strictly {AIMNET2_RXN_SUPPORTED_Z:?} (H, C, N, O)"
                    ),
                    "Route this system to r004-abinitio DFT or another cleared model supporting this element.",
                )
            })?;
            slots.push(slot);
        }

        let cell_opt = match boundary {
            BoundaryMode::Open => None,
            BoundaryMode::PeriodicDsf {
                cell_ang,
                rc_dsf_ang,
                alpha_per_ang,
            } => {
                if !rc_dsf_ang.is_finite() || rc_dsf_ang <= 0.0 {
                    return Err(PotentialError::new(
                        "FCHEM-IO-SCHEMA-INVALID",
                        format!("rc_dsf_ang={rc_dsf_ang} must be finite and > 0"),
                        "Supply a positive DSF Coulomb cutoff radius.",
                    ));
                }
                if !alpha_per_ang.is_finite() || alpha_per_ang < 0.0 {
                    return Err(PotentialError::new(
                        "FCHEM-IO-SCHEMA-INVALID",
                        format!("alpha_per_ang={alpha_per_ang} must be finite and >= 0"),
                        "Supply a non-negative DSF damping parameter.",
                    ));
                }
                Some(cell_ang)
            }
        };

        // Check PBC cell box >= 2 * r_cut for AEV (and for DSF if periodic).
        let nl_aev = build_neighbor_list(coords_ang, self.rc_s, cell_opt)?;
        let nl_dsf = match boundary {
            BoundaryMode::Open => None,
            BoundaryMode::PeriodicDsf {
                cell_ang,
                rc_dsf_ang,
                ..
            } => Some(build_neighbor_list(
                coords_ang,
                rc_dsf_ang.max(self.rc_sr),
                Some(cell_ang),
            )?),
        };

        // Also validate no overlapping atoms beyond AEV cutoff for open-boundary all-pairs Coulomb.
        let nt = self.n_threads;

        // 1. Precompute radial (gs) and vector (gv) AEV edge basis features + derivatives.
        let n_edges = nl_aev.entries.len();
        let mut gs = vec![0.0_f64; n_edges * N_SHIFTS];
        let mut dgs_dd = vec![0.0_f64; n_edges * N_SHIFTS];
        let mut gv = vec![0.0_f64; n_edges * N_SHIFTS * 3];
        let rc_s = self.rc_s;
        let eta_s = self.eta_s;
        let shifts_s = self.shifts_s;
        let pi_over_rc = PI / rc_s;

        parallel_row_chunks(&mut gs, N_SHIFTS, nt, |e0, chunk| {
            let ne = chunk.len() / N_SHIFTS;
            for k in 0..ne {
                let d = nl_aev.entries[e0 + k].dist;
                let dc = d.clamp(1.0e-6, rc_s);
                let fc = 0.5 * ((pi_over_rc * dc).cos() + 1.0);
                let dst = &mut chunk[k * N_SHIFTS..(k + 1) * N_SHIFTS];
                for g in 0..N_SHIFTS {
                    let dr = d - shifts_s[g];
                    dst[g] = (-eta_s * dr * dr).exp() * fc;
                }
            }
        });
        parallel_row_chunks(&mut dgs_dd, N_SHIFTS, nt, |e0, chunk| {
            let ne = chunk.len() / N_SHIFTS;
            for k in 0..ne {
                let d = nl_aev.entries[e0 + k].dist;
                let dc = d.clamp(1.0e-6, rc_s);
                let fc = 0.5 * ((pi_over_rc * dc).cos() + 1.0);
                let dfc = if d > 1.0e-6 && d < rc_s {
                    -0.5 * pi_over_rc * (pi_over_rc * d).sin()
                } else {
                    0.0
                };
                let dst = &mut chunk[k * N_SHIFTS..(k + 1) * N_SHIFTS];
                for g in 0..N_SHIFTS {
                    let dr = d - shifts_s[g];
                    let ex = (-eta_s * dr * dr).exp();
                    dst[g] = ex * (-2.0 * eta_s * dr * fc + dfc);
                }
            }
        });
        parallel_row_chunks(&mut gv, N_SHIFTS * 3, nt, |e0, chunk| {
            let ne = chunk.len() / (N_SHIFTS * 3);
            for k in 0..ne {
                let e = e0 + k;
                let u = nl_aev.entries[e].unit;
                let gse = &gs[e * N_SHIFTS..(e + 1) * N_SHIFTS];
                let dst = &mut chunk[k * N_SHIFTS * 3..(k + 1) * N_SHIFTS * 3];
                for g in 0..N_SHIFTS {
                    let v = gse[g];
                    dst[g * 3] = v * u[0];
                    dst[g * 3 + 1] = v * u[1];
                    dst[g * 3 + 2] = v * u[2];
                }
            }
        });

        // 2. Initial atomic feature vectors a0: [N, 256].
        let mut a0 = vec![0.0_f64; n * AIM_SIZE];
        for (i, &slot) in slots.iter().enumerate() {
            a0[i * AIM_SIZE..(i + 1) * AIM_SIZE].copy_from_slice(&self.afv_active[slot]);
        }

        // 3. Pass 0.
        let (ca0, proj_a0) =
            conv_sv_forward(&a0, &nl_aev, &gs, &gv, &self.conv_a_agh, true, nt);
        let mut x0 = vec![0.0_f64; n * PASS0_IN];
        for i in 0..n {
            let row = &mut x0[i * PASS0_IN..(i + 1) * PASS0_IN];
            row[..AIM_SIZE].copy_from_slice(&a0[i * AIM_SIZE..(i + 1) * AIM_SIZE]);
            row[AIM_SIZE..].copy_from_slice(&ca0[i * CONV_A_OUT..(i + 1) * CONV_A_OUT]);
        }
        let (y0, cache_mlp0) = self.mlp0.forward_with_cache(&x0, n, nt);
        let (q1, da0, cache_q0) = update_q_forward(&y0, None, n, 0.0);
        let a1: Vec<f64> = a0.iter().zip(da0.iter()).map(|(&u, &v)| u + v).collect();

        // 4. Pass 1.
        let (ca1, proj_a1) =
            conv_sv_forward(&a1, &nl_aev, &gs, &gv, &self.conv_a_agh, true, nt);
        let (cq1, proj_q1) =
            conv_sv_forward(&q1, &nl_aev, &gs, &gv, &self.conv_q_agh, false, nt);
        let mut x1 = vec![0.0_f64; n * PASS12_IN];
        for i in 0..n {
            let row = &mut x1[i * PASS12_IN..(i + 1) * PASS12_IN];
            row[..AIM_SIZE].copy_from_slice(&a1[i * AIM_SIZE..(i + 1) * AIM_SIZE]);
            row[AIM_SIZE..AIM_SIZE + CONV_A_OUT]
                .copy_from_slice(&ca1[i * CONV_A_OUT..(i + 1) * CONV_A_OUT]);
            row[AIM_SIZE + CONV_A_OUT] = q1[i];
            row[AIM_SIZE + CONV_A_OUT + 1..]
                .copy_from_slice(&cq1[i * CONV_Q_OUT..(i + 1) * CONV_Q_OUT]);
        }
        let (y1, cache_mlp1) = self.mlp1.forward_with_cache(&x1, n, nt);
        let (q2, da1, cache_q1) = update_q_forward(&y1, Some(&q1), n, 0.0);
        let a2: Vec<f64> = a1.iter().zip(da1.iter()).map(|(&u, &v)| u + v).collect();

        // 5. Pass 2.
        let (ca2, proj_a2) =
            conv_sv_forward(&a2, &nl_aev, &gs, &gv, &self.conv_a_agh, true, nt);
        let (cq2, proj_q2) =
            conv_sv_forward(&q2, &nl_aev, &gs, &gv, &self.conv_q_agh, false, nt);
        let mut x2 = vec![0.0_f64; n * PASS12_IN];
        for i in 0..n {
            let row = &mut x2[i * PASS12_IN..(i + 1) * PASS12_IN];
            row[..AIM_SIZE].copy_from_slice(&a2[i * AIM_SIZE..(i + 1) * AIM_SIZE]);
            row[AIM_SIZE..AIM_SIZE + CONV_A_OUT]
                .copy_from_slice(&ca2[i * CONV_A_OUT..(i + 1) * CONV_A_OUT]);
            row[AIM_SIZE + CONV_A_OUT] = q2[i];
            row[AIM_SIZE + CONV_A_OUT + 1..]
                .copy_from_slice(&cq2[i * CONV_Q_OUT..(i + 1) * CONV_Q_OUT]);
        }
        let (da2, cache_mlp2) = self.mlp2.forward_with_cache(&x2, n, nt);
        let aim: Vec<f64> = a2.iter().zip(da2.iter()).map(|(&u, &v)| u + v).collect();

        // 6. Energy head + atomic shifts (summed deterministically in ascending atom index).
        let (e_mlp_raw, cache_emlp) = self.energy_mlp.forward_with_cache(&aim, n, nt);
        let mut atomic_energies_ev = Vec::with_capacity(n);
        let mut e_short = 0.0_f64;
        for (i, &slot) in slots.iter().enumerate() {
            let ei = e_mlp_raw[i] + self.atomic_shifts[slot];
            atomic_energies_ev.push(ei);
            e_short += ei;
        }

        // 7. Embedded SRCoulomb subtraction + external LRCoulomb addition (exact energy, dq, F_coul).
        let mut d_q2 = vec![0.0_f64; n];
        let mut forces_coul = vec![[0.0_f64; 3]; n];
        let mut e_sr_per_atom = vec![0.0_f64; n];
        let mut e_lr_per_atom = vec![0.0_f64; n];
        let rc_sr = self.rc_sr;

        match boundary {
            BoundaryMode::Open => {
                // Pack per-atom results into disjoint rows `[e_sr_i, e_lr_i, dq_i, fx_i, fy_i, fz_i]`.
                let mut coul_rows = vec![0.0_f64; n * 6];
                parallel_row_chunks(&mut coul_rows, 6, nt, |row0, chunk| {
                    let nrows = chunk.len() / 6;
                    for r in 0..nrows {
                        let i = row0 + r;
                        let ri = coords_ang[i];
                        let qi = q2[i];
                        let mut esr_i = 0.0_f64;
                        let mut elr_i = 0.0_f64;
                        let mut dq_i = 0.0_f64;
                        let mut fx = 0.0_f64;
                        let mut fy = 0.0_f64;
                        let mut fz = 0.0_f64;
                        for j in 0..n {
                            if j == i {
                                continue;
                            }
                            let rj = coords_ang[j];
                            let dx = rj[0] - ri[0];
                            let dy = rj[1] - ri[1];
                            let dz = rj[2] - ri[2];
                            let d2 = dx * dx + dy * dy + dz * dz;
                            let d = d2.sqrt();
                            let inv_d = 1.0 / d;
                            let qj = q2[j];
                            let (k_sr, dk_sr) = exp_envelope_val_and_deriv_over_d(d, rc_sr);
                            let k_lr = inv_d;
                            let dk_lr = -inv_d * inv_d;
                            esr_i += qi * qj * k_sr;
                            elr_i += qi * qj * k_lr;
                            dq_i += qj * (k_lr - k_sr);
                            let fscale = qi * qj * (dk_lr - dk_sr) * inv_d;
                            fx += fscale * dx;
                            fy += fscale * dy;
                            fz += fscale * dz;
                        }
                        let dst = &mut chunk[r * 6..(r + 1) * 6];
                        dst[0] = COULOMB_FACTOR * esr_i;
                        dst[1] = COULOMB_FACTOR * elr_i;
                        dst[2] = 2.0 * COULOMB_FACTOR * dq_i;
                        dst[3] = 2.0 * COULOMB_FACTOR * fx;
                        dst[4] = 2.0 * COULOMB_FACTOR * fy;
                        dst[5] = 2.0 * COULOMB_FACTOR * fz;
                    }
                });
                for i in 0..n {
                    let row = &coul_rows[i * 6..(i + 1) * 6];
                    e_sr_per_atom[i] = row[0];
                    e_lr_per_atom[i] = row[1];
                    d_q2[i] = row[2];
                    forces_coul[i] = [row[3], row[4], row[5]];
                }
            }
            BoundaryMode::PeriodicDsf {
                rc_dsf_ang,
                alpha_per_ang,
                ..
            } => {
                let nl_c = nl_dsf.as_ref().expect("nl_dsf constructed for PeriodicDsf");
                let a_rc = alpha_per_ang * rc_dsf_ang;
                let erfc_rc = erfc_scalar(a_rc);
                let exp_rc = (-a_rc * a_rc).exp();
                let inv_rc = 1.0 / rc_dsf_ang;
                let shift = erfc_rc * inv_rc;
                let two_a_over_sqrt_pi = alpha_per_ang * FRAC_2_SQRT_PI;
                let force_shift = erfc_rc * inv_rc * inv_rc + two_a_over_sqrt_pi * exp_rc * inv_rc;
                let self_k = -(0.5 * erfc_rc * inv_rc + 0.5 * two_a_over_sqrt_pi);

                let mut coul_rows = vec![0.0_f64; n * 6];
                parallel_row_chunks(&mut coul_rows, 6, nt, |row0, chunk| {
                    let nrows = chunk.len() / 6;
                    for r in 0..nrows {
                        let i = row0 + r;
                        let qi = q2[i];
                        let mut esr_i = 0.0_f64;
                        let mut elr_i = 0.0_f64;
                        let mut dq_i = 0.0_f64;
                        let mut fx = 0.0_f64;
                        let mut fy = 0.0_f64;
                        let mut fz = 0.0_f64;
                        for entry in nl_c.neighbors(i) {
                            let qj = q2[entry.j];
                            let d = entry.dist;
                            let inv_d = entry.inv_dist;
                            let (k_sr, dk_sr) = exp_envelope_val_and_deriv_over_d(d, rc_sr);
                            let (k_lr, dk_lr) = if d < rc_dsf_ang {
                                let ar = alpha_per_ang * d;
                                let erfc_ar = erfc_scalar(ar);
                                let exp_ar = (-ar * ar).exp();
                                let k = erfc_ar * inv_d - shift + force_shift * (d - rc_dsf_ang);
                                let dk = -(erfc_ar * inv_d * inv_d
                                    + two_a_over_sqrt_pi * exp_ar * inv_d)
                                    + force_shift;
                                (k, dk)
                            } else {
                                (0.0, 0.0)
                            };
                            esr_i += qi * qj * k_sr;
                            elr_i += qi * qj * k_lr;
                            dq_i += qj * (k_lr - k_sr);
                            let fscale = qi * qj * (dk_lr - dk_sr);
                            fx += fscale * entry.unit[0];
                            fy += fscale * entry.unit[1];
                            fz += fscale * entry.unit[2];
                        }
                        let dst = &mut chunk[r * 6..(r + 1) * 6];
                        dst[0] = COULOMB_FACTOR * esr_i;
                        dst[1] = COULOMB_FACTOR * elr_i + (2.0 * COULOMB_FACTOR) * self_k * qi * qi;
                        dst[2] =
                            2.0 * COULOMB_FACTOR * dq_i + (4.0 * COULOMB_FACTOR) * self_k * qi;
                        dst[3] = 2.0 * COULOMB_FACTOR * fx;
                        dst[4] = 2.0 * COULOMB_FACTOR * fy;
                        dst[5] = 2.0 * COULOMB_FACTOR * fz;
                    }
                });
                for i in 0..n {
                    let row = &coul_rows[i * 6..(i + 1) * 6];
                    e_sr_per_atom[i] = row[0];
                    e_lr_per_atom[i] = row[1];
                    d_q2[i] = row[2];
                    forces_coul[i] = [row[3], row[4], row[5]];
                }
            }
        }

        let e_sr_coulomb_ev: f64 = e_sr_per_atom.iter().copied().sum();
        let e_lr_coulomb_ev: f64 = e_lr_per_atom.iter().copied().sum();
        let energy_ev = e_short - e_sr_coulomb_ev + e_lr_coulomb_ev;

        // 8. Reverse-mode backprop from energy_mlp -> Pass 2 -> Pass 1 -> Pass 0 -> AEV -> forces.
        let mut d_gs = vec![0.0_f64; n_edges * N_SHIFTS];
        let mut d_gv = vec![0.0_f64; n_edges * N_SHIFTS * 3];

        let d_e_mlp = vec![1.0_f64; n];
        let d_aim = self.energy_mlp.backward(&d_e_mlp, &cache_emlp, n, nt);

        // Pass 2 backward: aim = a2 + da2.
        let mut d_a2 = d_aim.clone();
        let d_x2 = self.mlp2.backward(&d_aim, &cache_mlp2, n, nt);
        let mut d_ca2 = vec![0.0_f64; n * CONV_A_OUT];
        let mut d_cq2 = vec![0.0_f64; n * CONV_Q_OUT];
        for i in 0..n {
            let row = &d_x2[i * PASS12_IN..(i + 1) * PASS12_IN];
            for k in 0..AIM_SIZE {
                d_a2[i * AIM_SIZE + k] += row[k];
            }
            d_ca2[i * CONV_A_OUT..(i + 1) * CONV_A_OUT]
                .copy_from_slice(&row[AIM_SIZE..AIM_SIZE + CONV_A_OUT]);
            d_q2[i] += row[AIM_SIZE + CONV_A_OUT];
            d_cq2[i * CONV_Q_OUT..(i + 1) * CONV_Q_OUT]
                .copy_from_slice(&row[AIM_SIZE + CONV_A_OUT + 1..]);
        }
        conv_sv_backward(
            &ConvSvInputs {
                dout: &d_ca2,
                feat: &a2,
                proj: &proj_a2,
                nl: &nl_aev,
                gs: &gs,
                gv: &gv,
                agh: &self.conv_a_agh,
                m_dim: N_FEAT,
                d2features: true,
                n_threads: nt,
            },
            &mut d_a2,
            &mut d_gs,
            &mut d_gv,
        );
        conv_sv_backward(
            &ConvSvInputs {
                dout: &d_cq2,
                feat: &q2,
                proj: &proj_q2,
                nl: &nl_aev,
                gs: &gs,
                gv: &gv,
                agh: &self.conv_q_agh,
                m_dim: 1,
                d2features: false,
                n_threads: nt,
            },
            &mut d_q2,
            &mut d_gs,
            &mut d_gv,
        );

        // Pass 1 backward: a2 = a1 + da1, q2 = update_q(y1, q1).
        let mut d_a1 = d_a2.clone();
        let mut d_q1 = vec![0.0_f64; n];
        let d_y1 = update_q_backward(&d_q2, &d_a2, &cache_q1, Some(&mut d_q1));
        let d_x1 = self.mlp1.backward(&d_y1, &cache_mlp1, n, nt);
        let mut d_ca1 = vec![0.0_f64; n * CONV_A_OUT];
        let mut d_cq1 = vec![0.0_f64; n * CONV_Q_OUT];
        for i in 0..n {
            let row = &d_x1[i * PASS12_IN..(i + 1) * PASS12_IN];
            for k in 0..AIM_SIZE {
                d_a1[i * AIM_SIZE + k] += row[k];
            }
            d_ca1[i * CONV_A_OUT..(i + 1) * CONV_A_OUT]
                .copy_from_slice(&row[AIM_SIZE..AIM_SIZE + CONV_A_OUT]);
            d_q1[i] += row[AIM_SIZE + CONV_A_OUT];
            d_cq1[i * CONV_Q_OUT..(i + 1) * CONV_Q_OUT]
                .copy_from_slice(&row[AIM_SIZE + CONV_A_OUT + 1..]);
        }
        conv_sv_backward(
            &ConvSvInputs {
                dout: &d_ca1,
                feat: &a1,
                proj: &proj_a1,
                nl: &nl_aev,
                gs: &gs,
                gv: &gv,
                agh: &self.conv_a_agh,
                m_dim: N_FEAT,
                d2features: true,
                n_threads: nt,
            },
            &mut d_a1,
            &mut d_gs,
            &mut d_gv,
        );
        conv_sv_backward(
            &ConvSvInputs {
                dout: &d_cq1,
                feat: &q1,
                proj: &proj_q1,
                nl: &nl_aev,
                gs: &gs,
                gv: &gv,
                agh: &self.conv_q_agh,
                m_dim: 1,
                d2features: false,
                n_threads: nt,
            },
            &mut d_q1,
            &mut d_gs,
            &mut d_gv,
        );

        // Pass 0 backward: a1 = a0 + da0, q1 = update_q(y0, None).
        let d_y0 = update_q_backward(&d_q1, &d_a1, &cache_q0, None);
        let d_x0 = self.mlp0.backward(&d_y0, &cache_mlp0, n, nt);
        let mut d_ca0 = vec![0.0_f64; n * CONV_A_OUT];
        for i in 0..n {
            let row = &d_x0[i * PASS0_IN..(i + 1) * PASS0_IN];
            d_ca0[i * CONV_A_OUT..(i + 1) * CONV_A_OUT].copy_from_slice(&row[AIM_SIZE..]);
        }
        let mut d_a0_unused = vec![0.0_f64; n * AIM_SIZE];
        conv_sv_backward(
            &ConvSvInputs {
                dout: &d_ca0,
                feat: &a0,
                proj: &proj_a0,
                nl: &nl_aev,
                gs: &gs,
                gv: &gv,
                agh: &self.conv_a_agh,
                m_dim: N_FEAT,
                d2features: true,
                n_threads: nt,
            },
            &mut d_a0_unused,
            &mut d_gs,
            &mut d_gv,
        );

        // 9. AEV edge gradients -> pair displacements -> exact Newton-3rd-law forces.
        let mut edge_de_ddr = vec![0.0_f64; n_edges * 3];
        parallel_row_chunks(&mut edge_de_ddr, 3, nt, |e0, chunk| {
            let ne = chunk.len() / 3;
            for k in 0..ne {
                let e = e0 + k;
                let entry = &nl_aev.entries[e];
                let u = entry.unit;
                let inv_d = entry.inv_dist;
                let gse = &gs[e * N_SHIFTS..(e + 1) * N_SHIFTS];
                let dgse_dd = &dgs_dd[e * N_SHIFTS..(e + 1) * N_SHIFTS];
                let dgs_e = &d_gs[e * N_SHIFTS..(e + 1) * N_SHIFTS];
                let dgv_e = &d_gv[e * N_SHIFTS * 3..(e + 1) * N_SHIFTS * 3];

                let mut de_dd = 0.0_f64;
                let mut dux = 0.0_f64;
                let mut duy = 0.0_f64;
                let mut duz = 0.0_f64;
                for g in 0..N_SHIFTS {
                    let gx = dgv_e[g * 3];
                    let gy = dgv_e[g * 3 + 1];
                    let gz = dgv_e[g * 3 + 2];
                    let dgs_tot = dgs_e[g] + (gx * u[0] + gy * u[1] + gz * u[2]);
                    de_dd += dgs_tot * dgse_dd[g];
                    let val = gse[g];
                    dux += gx * val;
                    duy += gy * val;
                    duz += gz * val;
                }
                let u_dot_du = u[0] * dux + u[1] * duy + u[2] * duz;
                let dst = &mut chunk[k * 3..(k + 1) * 3];
                dst[0] = de_dd * u[0] + (dux - u_dot_du * u[0]) * inv_d;
                dst[1] = de_dd * u[1] + (duy - u_dot_du * u[1]) * inv_d;
                dst[2] = de_dd * u[2] + (duz - u_dot_du * u[2]) * inv_d;
            }
        });

        // Deterministic ordered accumulation guarantees bitwise 1t == 8t AND sum(F) == 0.
        let mut forces_ev_per_ang = forces_coul;
        for i in 0..n {
            for e in nl_aev.offsets[i]..nl_aev.offsets[i + 1] {
                let j = nl_aev.entries[e].j;
                let gx = edge_de_ddr[e * 3];
                let gy = edge_de_ddr[e * 3 + 1];
                let gz = edge_de_ddr[e * 3 + 2];
                // dr = R_j - R_i => F_i = -dE/dR_i = +dE/ddr, F_j = -dE/dR_j = -dE/ddr.
                forces_ev_per_ang[i][0] += gx;
                forces_ev_per_ang[i][1] += gy;
                forces_ev_per_ang[i][2] += gz;
                forces_ev_per_ang[j][0] -= gx;
                forces_ev_per_ang[j][1] -= gy;
                forces_ev_per_ang[j][2] -= gz;
            }
        }

        if !energy_ev.is_finite()
            || forces_ev_per_ang
                .iter()
                .any(|f| !f[0].is_finite() || !f[1].is_finite() || !f[2].is_finite())
        {
            return Err(PotentialError::new(
                "FCHEM-NUM-NONFINITE",
                "non-finite energy or force encountered during AIMNet2 evaluation",
                "Inspect input geometry for near-singular atomic separations.",
            ));
        }

        Ok(AimNet2Output {
            claim_class: ClaimClass::Estimated,
            provenance: PROVENANCE_TAG,
            admitted: false,
            writes_to_chemdb: false,
            weights_blake3: self.weights_blake3.clone(),
            energy_ev,
            forces_ev_per_ang,
            charges_e: q2,
            atomic_energies_ev,
            e_sr_coulomb_ev,
            e_lr_coulomb_ev,
        })
    }

    /// Evaluate neutral closed-shell geometry in Angstrom using the configured [`BoundaryMode`].
    pub fn eval_angstrom(
        &self,
        z: &[u8],
        coords_ang: &[[f64; 3]],
    ) -> Result<AimNet2Output, PotentialError> {
        self.eval_angstrom_with_state(z, coords_ang, 0, 1, self.boundary)
    }

    /// Evaluate a slice of ensemble members and compute mean + population std dev for fast
    /// uncertainty triage (`FW-55.02` step 4; consumed by `FW-55.04`).
    pub fn eval_ensemble_angstrom(
        members: &[Self],
        z: &[u8],
        coords_ang: &[[f64; 3]],
        boundary: BoundaryMode,
    ) -> Result<EnsembleOutput, PotentialError> {
        if members.is_empty() {
            return Err(PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                "empty MLIP ensemble (0 members)",
                "Load at least one verified AIMNet2 ensemble member.",
            ));
        }
        let m = members.len();
        let n = z.len();
        let mut outs = Vec::with_capacity(m);
        for model in members {
            outs.push(model.eval_angstrom_with_state(z, coords_ang, 0, 1, boundary)?);
        }
        let inv_m = 1.0 / (m as f64);
        let energy_mean_ev = outs.iter().map(|o| o.energy_ev).sum::<f64>() * inv_m;
        let energy_var = outs
            .iter()
            .map(|o| {
                let d = o.energy_ev - energy_mean_ev;
                d * d
            })
            .sum::<f64>()
            * inv_m;
        let mut forces_mean = vec![[0.0_f64; 3]; n];
        let mut charges_mean = vec![0.0_f64; n];
        for o in &outs {
            for i in 0..n {
                for d in 0..3 {
                    forces_mean[i][d] += o.forces_ev_per_ang[i][d] * inv_m;
                }
                charges_mean[i] += o.charges_e[i] * inv_m;
            }
        }
        let mut force_max_std = 0.0_f64;
        for i in 0..n {
            for d in 0..3 {
                let var = outs
                    .iter()
                    .map(|o| {
                        let diff = o.forces_ev_per_ang[i][d] - forces_mean[i][d];
                        diff * diff
                    })
                    .sum::<f64>()
                    * inv_m;
                force_max_std = force_max_std.max(var.sqrt());
            }
        }
        Ok(EnsembleOutput {
            claim_class: ClaimClass::Estimated,
            provenance: PROVENANCE_TAG,
            admitted: false,
            writes_to_chemdb: false,
            n_members: m,
            energy_mean_ev,
            energy_std_ev: energy_var.sqrt(),
            forces_mean_ev_per_ang: forces_mean,
            force_max_std_ev_per_ang: force_max_std,
            charges_mean_e: charges_mean,
        })
    }
}

impl ConservativePotential for AimNet2Model {
    fn eval(&self, z: &[u8], r_bohr: &[[f64; 3]]) -> Result<(f64, Vec<[f64; 3]>), PotentialError> {
        let coords_ang: Vec<[f64; 3]> = r_bohr
            .iter()
            .map(|r| [r[0] * BOHR_TO_ANG, r[1] * BOHR_TO_ANG, r[2] * BOHR_TO_ANG])
            .collect();
        let out = self.eval_angstrom(z, &coords_ang)?;
        let e_ha = out.energy_ev * EV_TO_HARTREE;
        let f_au: Vec<[f64; 3]> = out
            .forces_ev_per_ang
            .into_iter()
            .map(|f| {
                [
                    f[0] * EV_PER_ANG_TO_HA_PER_BOHR,
                    f[1] * EV_PER_ANG_TO_HA_PER_BOHR,
                    f[2] * EV_PER_ANG_TO_HA_PER_BOHR,
                ]
            })
            .collect();
        Ok((e_ha, f_au))
    }
}

/// Expose exact GELU + derivative helper for internal verification.
#[must_use]
pub fn gelu_and_derivative(x: f64) -> (f64, f64) {
    gelu_val_and_deriv(x)
}

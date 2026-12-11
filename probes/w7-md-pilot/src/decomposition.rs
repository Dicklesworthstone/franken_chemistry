//! Parallel decomposition modes C2 (fixed worker partition) and C1 (thread-count-independent
//! canonical reduction) for `BET-18` (`BD-188.05`; §45.1; `CG5-04`, `CG5-05`, `PD-42`).
//!
//! All parallelism uses `std::thread::scope` strictly capped at `<= 8` threads (RULE 1.1),
//! `#![forbid(unsafe_code)]`, and zero external crates.
//!
//! - [`DecompositionMode::C2FixedPartition`]: fixed worker partition across `threads` (`1..=8`).
//!   Two runs at the same fixed worker count execute the exact same reduction tree and replay
//!   bitwise (`C2 = OneHost`, §45.1; `CG5-05`).
//! - [`DecompositionMode::C1OrderInvariant`]: declared same-ISA C1 algorithm
//!   ([`C1_ALGORITHM_NAME`]): parallel map over canonical pair, bonded, and reciprocal-space
//!   wavevector arrays into canonical per-item slots followed by thread-count-independent
//!   canonical ordered reduction. Outputs (`energies`, `forces`, and multi-step `VelocityVerlet`
//!   trajectories) are **bit-for-bit identical** across `1, 2, 4, and 8` threads.
//! - [`DecompositionMode::C1PlantedThreadOrderDependent`]: planted `PD-42` defect executing
//!   worker-chunk-order floating-point reduction under the C1 path so changing thread count
//!   alters floating-point parenthesization and diverges at the bit level.

#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::f64::consts::{FRAC_2_SQRT_PI, PI};
use std::fmt;

use crate::b3;
use crate::bonded::{
    AllAtomForceEvaluation, AllAtomSystem, AllAtomTermMask, BoundaryCondition, PairContribution,
    PairExclusionKind, eval_pair_contribution_with_kind, fourier_torsion_energy_forces,
};
use crate::electrostatics::{
    ElectrostaticsScheme, ReciprocalWavevector, build_ewald_wavevectors,
};
use crate::lj::{harmonic_angle_from_disps, harmonic_bond_from_disp, rb_torsion_from_disps};
use crate::neighbour::{CellVerletList, MAX_THREADS, NeighbourError};
use crate::verlet::{ForceProvider, VelocityVerlet};

/// Declared C1 deterministic reduction algorithm recorded in the probe configuration (`BD-188.05`).
///
/// Comparison scope: same-ISA (`f64`, IEEE-754 round-to-nearest-even).
pub const C1_ALGORITHM_NAME: &str =
    "canonical-per-interaction-parallel-map-and-canonical-ordered-reduction-f64-same-isa";

/// `1 / sqrt(pi)`.
const INV_SQRT_PI: f64 = 0.5 * FRAC_2_SQRT_PI;

/// Parallel force-evaluation decomposition mode (`BD-188.05`; `BET-18`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecompositionMode {
    /// C2 (`OneHost`): fixed worker partition at `threads` (`1..=8`); bitwise replay at fixed count.
    C2FixedPartition { threads: usize },
    /// C1 (`DeterministicPerIsa`): thread-count-independent canonical reduction across `1, 2, 4, 8`.
    C1OrderInvariant { threads: usize },
    /// Planted `PD-42` defect: thread-order-dependent floating-point chunk reduction under C1.
    C1PlantedThreadOrderDependent { threads: usize },
}

impl DecompositionMode {
    /// Thread count configured for this mode.
    #[must_use]
    pub const fn threads(self) -> usize {
        match self {
            Self::C2FixedPartition { threads }
            | Self::C1OrderInvariant { threads }
            | Self::C1PlantedThreadOrderDependent { threads } => threads,
        }
    }

    /// Short mode label for §56.0 logs.
    #[must_use]
    pub const fn mode_label(self) -> &'static str {
        match self {
            Self::C2FixedPartition { .. } => "c2-fixed-partition",
            Self::C1OrderInvariant { .. } => "c1-order-invariant",
            Self::C1PlantedThreadOrderDependent { .. } => "c1-planted-pd42-thread-order",
        }
    }

    /// Validate RULE 1.1 thread-count cap (`1..=8`).
    pub fn validate(self) -> Result<(), DecompositionError> {
        let t = self.threads();
        if !(1..=MAX_THREADS).contains(&t) {
            return Err(DecompositionError::InvalidThreadCount {
                requested: t,
                max: MAX_THREADS,
            });
        }
        Ok(())
    }
}

/// Errors validating parallel decomposition configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecompositionError {
    InvalidThreadCount { requested: usize, max: usize },
}

impl fmt::Display for DecompositionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidThreadCount { requested, max } => write!(
                f,
                "decomposition thread count {requested} outside RULE 1.1 cap 1..={max}"
            ),
        }
    }
}

impl std::error::Error for DecompositionError {}

/// Evaluate all-atom forces and energies under the requested [`DecompositionMode`] (`BD-188.05`).
pub fn evaluate_all_atom_decomposed(
    sys: &AllAtomSystem,
    positions: &[[f64; 3]],
    bc: BoundaryCondition,
    mask: AllAtomTermMask,
    mode: DecompositionMode,
) -> Result<AllAtomForceEvaluation, DecompositionError> {
    evaluate_all_atom_decomposed_with_pairs(sys, positions, bc, mask, mode, None, None)
}

/// Evaluate all-atom forces and energies under [`DecompositionMode`] using an optional `O(N)`
/// [`CellVerletList`] normal pair list (with `excluded ∪ pairs_14` evaluated directly in `O(N)`)
/// and optional precomputed Ewald wavevectors.
pub fn evaluate_all_atom_decomposed_with_pairs(
    sys: &AllAtomSystem,
    positions: &[[f64; 3]],
    bc: BoundaryCondition,
    mask: AllAtomTermMask,
    mode: DecompositionMode,
    normal_pairs: Option<&[(u32, u32)]>,
    cached_wavevectors: Option<&[ReciprocalWavevector]>,
) -> Result<AllAtomForceEvaluation, DecompositionError> {
    mode.validate()?;
    assert_eq!(
        positions.len(),
        sys.topology.n_atoms(),
        "evaluate_all_atom_decomposed: positions.len() ({}) != topology.n_atoms() ({})",
        positions.len(),
        sys.topology.n_atoms()
    );
    let threads = mode.threads();
    match mode {
        DecompositionMode::C1OrderInvariant { .. } => Ok(eval_c1_order_invariant(
            sys,
            positions,
            bc,
            mask,
            threads,
            normal_pairs,
            cached_wavevectors,
        )),
        DecompositionMode::C2FixedPartition { .. }
        | DecompositionMode::C1PlantedThreadOrderDependent { .. } => Ok(eval_chunk_partitioned(
            sys,
            positions,
            bc,
            mask,
            threads,
            normal_pairs,
            cached_wavevectors,
        )),
    }
}

/// C1 order-invariant parallel evaluation: parallel map into canonical index order followed by
/// thread-count-independent canonical ordered reduction (bitwise identical across `1, 2, 4, 8`).
fn eval_c1_order_invariant(
    sys: &AllAtomSystem,
    positions: &[[f64; 3]],
    bc: BoundaryCondition,
    mask: AllAtomTermMask,
    threads: usize,
    normal_pairs: Option<&[(u32, u32)]>,
    cached_wavevectors: Option<&[ReciprocalWavevector]>,
) -> AllAtomForceEvaluation {
    let n = positions.len();
    let mut forces = vec![[0.0; 3]; n];

    // Canonical bonded evaluations (parallel map -> canonical index reduction).
    let mut u_bond = 0.0;
    if mask.bonds {
        let bonds = &sys.topology.bonds;
        let bond_outs = parallel_map(bonds, threads, |b| {
            let d = bc.displacement(positions[b.i], positions[b.j]);
            let (u, fi, fj) = harmonic_bond_from_disp(d, b.params);
            (b.i, b.j, u, fi, fj)
        });
        for (i, j, u, fi, fj) in bond_outs {
            u_bond += u;
            add_in_place(&mut forces[i], fi);
            add_in_place(&mut forces[j], fj);
        }
    }

    let mut u_angle = 0.0;
    if mask.angles {
        let angles = &sys.topology.angles;
        let angle_outs = parallel_map(angles, threads, |a| {
            let u_vec = bc.displacement(positions[a.i], positions[a.j]);
            let v_vec = bc.displacement(positions[a.k], positions[a.j]);
            let (u, fi, fj, fk) = harmonic_angle_from_disps(u_vec, v_vec, a.params);
            (a.i, a.j, a.k, u, fi, fj, fk)
        });
        for (i, j, k, u, fi, fj, fk) in angle_outs {
            u_angle += u;
            add_in_place(&mut forces[i], fi);
            add_in_place(&mut forces[j], fj);
            add_in_place(&mut forces[k], fk);
        }
    }

    let mut u_fourier_torsion = 0.0;
    if mask.fourier_torsions {
        let ftors = &sys.topology.fourier_torsions;
        let ft_outs = parallel_map(ftors, threads, |&t| {
            let (u, fi, fj, fk, fl) = fourier_torsion_energy_forces(
                positions[t.i],
                positions[t.j],
                positions[t.k],
                positions[t.l],
                bc,
                t,
            );
            (t.i, t.j, t.k, t.l, u, fi, fj, fk, fl)
        });
        for (i, j, k, l, u, fi, fj, fk, fl) in ft_outs {
            u_fourier_torsion += u;
            add_in_place(&mut forces[i], fi);
            add_in_place(&mut forces[j], fj);
            add_in_place(&mut forces[k], fk);
            add_in_place(&mut forces[l], fl);
        }
    }

    let mut u_rb_torsion = 0.0;
    if mask.rb_torsions {
        let rbtors = &sys.topology.rb_torsions;
        let rb_outs = parallel_map(rbtors, threads, |t| {
            let b1 = bc.displacement(positions[t.j], positions[t.i]);
            let b2 = bc.displacement(positions[t.k], positions[t.j]);
            let b3 = bc.displacement(positions[t.l], positions[t.k]);
            let (u, fi, fj, fk, fl) = rb_torsion_from_disps(b1, b2, b3, t.params);
            (t.i, t.j, t.k, t.l, u, fi, fj, fk, fl)
        });
        for (i, j, k, l, u, fi, fj, fk, fl) in rb_outs {
            u_rb_torsion += u;
            add_in_place(&mut forces[i], fi);
            add_in_place(&mut forces[j], fj);
            add_in_place(&mut forces[k], fk);
            add_in_place(&mut forces[l], fl);
        }
    }

    let mut u_lj_pair = 0.0;
    let mut u_lj_14 = 0.0;
    let mut u_coul_real = 0.0;
    let mut u_coul_14 = 0.0;
    let mut u_coul_recip = 0.0;
    let mut u_coul_self = 0.0;
    let mut u_coul_background = 0.0;

    let mut reduce_pair_outs = |outs: Vec<PairContribution>| {
        for p in outs {
            u_lj_pair += p.u_lj_pair;
            u_lj_14 += p.u_lj_14;
            u_coul_real += p.u_coul_real;
            u_coul_14 += p.u_coul_14;
            u_coul_recip += p.u_coul_recip_adj;
            if p.f_on_i != [0.0; 3] {
                add_in_place(&mut forces[p.i], p.f_on_i);
                sub_in_place(&mut forces[p.j], p.f_on_i);
            }
        }
    };

    if let Some(pairs) = normal_pairs {
        // O(N) neighbour-list path: canonical ascending pairs -> thread-invariant reduction.
        let normal_outs = parallel_map(pairs, threads, |&(iu, ju)| {
            eval_pair_contribution_with_kind(
                sys,
                positions,
                bc,
                mask,
                iu as usize,
                ju as usize,
                PairExclusionKind::Normal,
            )
        });
        reduce_pair_outs(normal_outs);

        if mask.coulomb_recip
            && matches!(bc, BoundaryCondition::Periodic(_))
            && matches!(sys.electrostatics, ElectrostaticsScheme::Ewald { .. })
        {
            let excl_vec: Vec<(usize, usize)> =
                sys.topology.exclusions.excluded.iter().copied().collect();
            let excl_outs = parallel_map(&excl_vec, threads, |&(i, j)| {
                eval_pair_contribution_with_kind(
                    sys,
                    positions,
                    bc,
                    mask,
                    i,
                    j,
                    PairExclusionKind::Excluded,
                )
            });
            reduce_pair_outs(excl_outs);
        }
        if mask.lj_14 || mask.coulomb_14 {
            let p14_vec: Vec<(usize, usize)> =
                sys.topology.exclusions.pairs_14.iter().copied().collect();
            let p14_outs = parallel_map(&p14_vec, threads, |&(i, j)| {
                eval_pair_contribution_with_kind(
                    sys,
                    positions,
                    bc,
                    mask,
                    i,
                    j,
                    PairExclusionKind::Scaled14,
                )
            });
            reduce_pair_outs(p14_outs);
        }
    } else {
        // Exhaustive canonical lexicographic pair list (i < j).
        let mut canonical_pairs = Vec::with_capacity(n * n.saturating_sub(1) / 2);
        for i in 0..n {
            for j in (i + 1)..n {
                canonical_pairs.push((i, j));
            }
        }
        let pair_outs = parallel_map(&canonical_pairs, threads, |&(i, j)| {
            let kind = sys.topology.exclusions.classify(i, j);
            eval_pair_contribution_with_kind(sys, positions, bc, mask, i, j, kind)
        });
        reduce_pair_outs(pair_outs);
    }

    // Reciprocal Ewald: parallel map over canonical wavevectors -> canonical k-order reduction
    // for u_recip and parallel per-atom reduction in canonical k-order (independent of `threads`).
    if mask.coulomb_recip
        && let (
            BoundaryCondition::Periodic(box_dims),
            ElectrostaticsScheme::Ewald {
                alpha,
                k_max,
                coulomb_constant,
                ..
            },
        ) = (bc, sys.electrostatics)
    {
        let charges = sys.topology.charges();
        let owned_wv;
        let wavevectors = match cached_wavevectors {
            Some(pre) => pre,
            None => {
                owned_wv = build_ewald_wavevectors(box_dims, alpha, k_max, coulomb_constant);
                &owned_wv
            }
        };
        let sf: Vec<(f64, f64, f64)> = parallel_map(wavevectors, threads, |wv| {
            let [kx, ky, kz] = wv.k;
            let mut s_re = 0.0;
            let mut s_im = 0.0;
            for i in 0..n {
                let qi = charges[i];
                if qi == 0.0 {
                    continue;
                }
                let r = positions[i];
                let kr = kx * r[0] + ky * r[1] + kz * r[2];
                let (sin_kr, cos_kr) = kr.sin_cos();
                s_re += qi * cos_kr;
                s_im += qi * sin_kr;
            }
            let u_k = wv.weight_ke * (s_re * s_re + s_im * s_im);
            (u_k, s_re, s_im)
        });
        for &(u_k, _, _) in &sf {
            u_coul_recip += u_k;
        }
        // Per-atom force reduction in parallel across atoms `0..n`; each atom sums k = 0..M_k
        // in identical canonical wavevector order regardless of `threads`.
        let atom_indices: Vec<usize> = (0..n).collect();
        let recip_forces = parallel_map(&atom_indices, threads, |&i| {
            let qi = charges[i];
            if qi == 0.0 {
                return [0.0; 3];
            }
            let r = positions[i];
            let mut fi = [0.0; 3];
            for (wv, &(_, s_re, s_im)) in wavevectors.iter().zip(sf.iter()) {
                let [kx, ky, kz] = wv.k;
                let kr = kx * r[0] + ky * r[1] + kz * r[2];
                let (sin_kr, cos_kr) = kr.sin_cos();
                let coeff = 2.0 * wv.weight_ke * qi * (s_re * sin_kr - s_im * cos_kr);
                fi[0] += coeff * kx;
                fi[1] += coeff * ky;
                fi[2] += coeff * kz;
            }
            fi
        });
        for (dst, src) in forces.iter_mut().zip(recip_forces) {
            add_in_place(dst, src);
        }

        let mut q2_sum = 0.0;
        let mut q_sum = 0.0;
        for &q in &charges {
            q2_sum += q * q;
            q_sum += q;
        }
        u_coul_self = -coulomb_constant * (alpha * INV_SQRT_PI) * q2_sum;
        let volume = box_dims[0] * box_dims[1] * box_dims[2];
        u_coul_background =
            -coulomb_constant * (PI / (2.0 * alpha * alpha * volume)) * (q_sum * q_sum);
    }

    AllAtomForceEvaluation {
        u_bond,
        u_angle,
        u_fourier_torsion,
        u_rb_torsion,
        u_lj_pair,
        u_lj_14,
        u_coul_real,
        u_coul_14,
        u_coul_recip,
        u_coul_self,
        u_coul_background,
        forces,
    }
}

/// Fixed-worker-partition evaluation (`C2FixedPartition`, and also used as the planted
/// thread-order-dependent `PD-42` defect under the C1 path): each worker accumulates its
/// assigned chunk into a worker-local force/energy buffer, then buffers are summed in worker
/// order `0..threads`. Bitwise identical at a fixed thread count, but floating-point
/// parenthesization depends on `threads`.
fn eval_chunk_partitioned(
    sys: &AllAtomSystem,
    positions: &[[f64; 3]],
    bc: BoundaryCondition,
    mask: AllAtomTermMask,
    threads: usize,
    normal_pairs: Option<&[(u32, u32)]>,
    cached_wavevectors: Option<&[ReciprocalWavevector]>,
) -> AllAtomForceEvaluation {
    let n = positions.len();
    let exhaustive_pairs: Vec<(usize, usize)> = if normal_pairs.is_some() {
        Vec::new()
    } else {
        let mut v = Vec::with_capacity(n * n.saturating_sub(1) / 2);
        for i in 0..n {
            for j in (i + 1)..n {
                v.push((i, j));
            }
        }
        v
    };
    let excl_vec: Vec<(usize, usize)> = if normal_pairs.is_some()
        && mask.coulomb_recip
        && matches!(bc, BoundaryCondition::Periodic(_))
        && matches!(sys.electrostatics, ElectrostaticsScheme::Ewald { .. })
    {
        sys.topology.exclusions.excluded.iter().copied().collect()
    } else {
        Vec::new()
    };
    let p14_vec: Vec<(usize, usize)> =
        if normal_pairs.is_some() && (mask.lj_14 || mask.coulomb_14) {
            sys.topology.exclusions.pairs_14.iter().copied().collect()
        } else {
            Vec::new()
        };

    let charges = sys.topology.charges();
    let owned_wv: Vec<ReciprocalWavevector>;
    let wavevectors: &[ReciprocalWavevector] = if mask.coulomb_recip {
        if let (
            BoundaryCondition::Periodic(box_dims),
            ElectrostaticsScheme::Ewald {
                alpha,
                k_max,
                coulomb_constant,
                ..
            },
        ) = (bc, sys.electrostatics)
        {
            match cached_wavevectors {
                Some(pre) => pre,
                None => {
                    owned_wv = build_ewald_wavevectors(box_dims, alpha, k_max, coulomb_constant);
                    &owned_wv
                }
            }
        } else {
            &[]
        }
    } else {
        &[]
    };

    let worker_fn = |tid: usize| -> AllAtomForceEvaluation {
        let mut forces = vec![[0.0; 3]; n];
        let mut u_bond = 0.0;
        let mut u_angle = 0.0;
        let mut u_fourier_torsion = 0.0;
        let mut u_rb_torsion = 0.0;
        let mut u_lj_pair = 0.0;
        let mut u_lj_14 = 0.0;
        let mut u_coul_real = 0.0;
        let mut u_coul_14 = 0.0;
        let mut u_coul_recip = 0.0;

        if mask.bonds {
            let (s, e) = chunk_range(sys.topology.bonds.len(), threads, tid);
            for b in &sys.topology.bonds[s..e] {
                let d = bc.displacement(positions[b.i], positions[b.j]);
                let (u, fi, fj) = harmonic_bond_from_disp(d, b.params);
                u_bond += u;
                add_in_place(&mut forces[b.i], fi);
                add_in_place(&mut forces[b.j], fj);
            }
        }
        if mask.angles {
            let (s, e) = chunk_range(sys.topology.angles.len(), threads, tid);
            for a in &sys.topology.angles[s..e] {
                let u_vec = bc.displacement(positions[a.i], positions[a.j]);
                let v_vec = bc.displacement(positions[a.k], positions[a.j]);
                let (u, fi, fj, fk) = harmonic_angle_from_disps(u_vec, v_vec, a.params);
                u_angle += u;
                add_in_place(&mut forces[a.i], fi);
                add_in_place(&mut forces[a.j], fj);
                add_in_place(&mut forces[a.k], fk);
            }
        }
        if mask.fourier_torsions {
            let (s, e) = chunk_range(sys.topology.fourier_torsions.len(), threads, tid);
            for &t in &sys.topology.fourier_torsions[s..e] {
                let (u, fi, fj, fk, fl) = fourier_torsion_energy_forces(
                    positions[t.i],
                    positions[t.j],
                    positions[t.k],
                    positions[t.l],
                    bc,
                    t,
                );
                u_fourier_torsion += u;
                add_in_place(&mut forces[t.i], fi);
                add_in_place(&mut forces[t.j], fj);
                add_in_place(&mut forces[t.k], fk);
                add_in_place(&mut forces[t.l], fl);
            }
        }
        if mask.rb_torsions {
            let (s, e) = chunk_range(sys.topology.rb_torsions.len(), threads, tid);
            for t in &sys.topology.rb_torsions[s..e] {
                let b1 = bc.displacement(positions[t.j], positions[t.i]);
                let b2 = bc.displacement(positions[t.k], positions[t.j]);
                let b3 = bc.displacement(positions[t.l], positions[t.k]);
                let (u, fi, fj, fk, fl) = rb_torsion_from_disps(b1, b2, b3, t.params);
                u_rb_torsion += u;
                add_in_place(&mut forces[t.i], fi);
                add_in_place(&mut forces[t.j], fj);
                add_in_place(&mut forces[t.k], fk);
                add_in_place(&mut forces[t.l], fl);
            }
        }

        let mut accum_pair = |p: PairContribution| {
            u_lj_pair += p.u_lj_pair;
            u_lj_14 += p.u_lj_14;
            u_coul_real += p.u_coul_real;
            u_coul_14 += p.u_coul_14;
            u_coul_recip += p.u_coul_recip_adj;
            if p.f_on_i != [0.0; 3] {
                add_in_place(&mut forces[p.i], p.f_on_i);
                sub_in_place(&mut forces[p.j], p.f_on_i);
            }
        };

        if let Some(pairs) = normal_pairs {
            let (ps, pe) = chunk_range(pairs.len(), threads, tid);
            for &(iu, ju) in &pairs[ps..pe] {
                accum_pair(eval_pair_contribution_with_kind(
                    sys,
                    positions,
                    bc,
                    mask,
                    iu as usize,
                    ju as usize,
                    PairExclusionKind::Normal,
                ));
            }
            let (xs, xe) = chunk_range(excl_vec.len(), threads, tid);
            for &(i, j) in &excl_vec[xs..xe] {
                accum_pair(eval_pair_contribution_with_kind(
                    sys,
                    positions,
                    bc,
                    mask,
                    i,
                    j,
                    PairExclusionKind::Excluded,
                ));
            }
            let (s14, e14) = chunk_range(p14_vec.len(), threads, tid);
            for &(i, j) in &p14_vec[s14..e14] {
                accum_pair(eval_pair_contribution_with_kind(
                    sys,
                    positions,
                    bc,
                    mask,
                    i,
                    j,
                    PairExclusionKind::Scaled14,
                ));
            }
        } else {
            let (ps, pe) = chunk_range(exhaustive_pairs.len(), threads, tid);
            for &(i, j) in &exhaustive_pairs[ps..pe] {
                let kind = sys.topology.exclusions.classify(i, j);
                accum_pair(eval_pair_contribution_with_kind(
                    sys, positions, bc, mask, i, j, kind,
                ));
            }
        }

        let (ks, ke) = chunk_range(wavevectors.len(), threads, tid);
        for wv in &wavevectors[ks..ke] {
            let [kx, ky, kz] = wv.k;
            let mut s_re = 0.0;
            let mut s_im = 0.0;
            for i in 0..n {
                let qi = charges[i];
                if qi == 0.0 {
                    continue;
                }
                let r = positions[i];
                let kr = kx * r[0] + ky * r[1] + kz * r[2];
                let (sin_kr, cos_kr) = kr.sin_cos();
                s_re += qi * cos_kr;
                s_im += qi * sin_kr;
            }
            u_coul_recip += wv.weight_ke * (s_re * s_re + s_im * s_im);
            let two_w = 2.0 * wv.weight_ke;
            for i in 0..n {
                let qi = charges[i];
                if qi == 0.0 {
                    continue;
                }
                let r = positions[i];
                let kr = kx * r[0] + ky * r[1] + kz * r[2];
                let (sin_kr, cos_kr) = kr.sin_cos();
                let coeff = two_w * qi * (s_re * sin_kr - s_im * cos_kr);
                forces[i][0] += coeff * kx;
                forces[i][1] += coeff * ky;
                forces[i][2] += coeff * kz;
            }
        }

        AllAtomForceEvaluation {
            u_bond,
            u_angle,
            u_fourier_torsion,
            u_rb_torsion,
            u_lj_pair,
            u_lj_14,
            u_coul_real,
            u_coul_14,
            u_coul_recip,
            u_coul_self: 0.0,
            u_coul_background: 0.0,
            forces,
        }
    };

    let partials: Vec<AllAtomForceEvaluation> = if threads == 1 {
        vec![worker_fn(0)]
    } else {
        std::thread::scope(|s| {
            let mut handles = Vec::with_capacity(threads);
            for tid in 0..threads {
                handles.push(s.spawn(move || worker_fn(tid)));
            }
            handles
                .into_iter()
                .map(|h| h.join().expect("decomposition worker panicked"))
                .collect()
        })
    };

    let mut total = AllAtomForceEvaluation {
        u_bond: 0.0,
        u_angle: 0.0,
        u_fourier_torsion: 0.0,
        u_rb_torsion: 0.0,
        u_lj_pair: 0.0,
        u_lj_14: 0.0,
        u_coul_real: 0.0,
        u_coul_14: 0.0,
        u_coul_recip: 0.0,
        u_coul_self: 0.0,
        u_coul_background: 0.0,
        forces: vec![[0.0; 3]; n],
    };

    for part in partials {
        total.u_bond += part.u_bond;
        total.u_angle += part.u_angle;
        total.u_fourier_torsion += part.u_fourier_torsion;
        total.u_rb_torsion += part.u_rb_torsion;
        total.u_lj_pair += part.u_lj_pair;
        total.u_lj_14 += part.u_lj_14;
        total.u_coul_real += part.u_coul_real;
        total.u_coul_14 += part.u_coul_14;
        total.u_coul_recip += part.u_coul_recip;
        for (dst, src) in total.forces.iter_mut().zip(part.forces.iter()) {
            add_in_place(dst, *src);
        }
    }

    if mask.coulomb_recip
        && let (
            BoundaryCondition::Periodic(box_dims),
            ElectrostaticsScheme::Ewald {
                alpha,
                coulomb_constant,
                ..
            },
        ) = (bc, sys.electrostatics)
    {
        let mut q2_sum = 0.0;
        let mut q_sum = 0.0;
        for &q in &charges {
            q2_sum += q * q;
            q_sum += q;
        }
        total.u_coul_self = -coulomb_constant * (alpha * INV_SQRT_PI) * q2_sum;
        let volume = box_dims[0] * box_dims[1] * box_dims[2];
        total.u_coul_background =
            -coulomb_constant * (PI / (2.0 * alpha * alpha * volume)) * (q_sum * q_sum);
    }

    total
}

struct DecomposedNeighbourCache {
    nlist: CellVerletList,
    all_exclusions: BTreeSet<(usize, usize)>,
    wavevectors: Option<Vec<ReciprocalWavevector>>,
}

/// Force provider wiring [`DecompositionMode`] into `BD-119`'s [`VelocityVerlet`] for trajectory
/// bitwise-replay, thread-count-invariance checks (`BD-188.05`), and `O(N)` [`CellVerletList`]
/// scaling (`BD-189`).
pub struct DecomposedAllAtomProvider<'a> {
    pub system: &'a AllAtomSystem,
    pub boundary: BoundaryCondition,
    pub mode: DecompositionMode,
    pub last_eval: Option<AllAtomForceEvaluation>,
    cache: Option<DecomposedNeighbourCache>,
}

impl<'a> DecomposedAllAtomProvider<'a> {
    /// Construct a decomposed force provider validating `mode`'s RULE 1.1 thread bound.
    pub fn try_new(
        system: &'a AllAtomSystem,
        boundary: BoundaryCondition,
        mode: DecompositionMode,
    ) -> Result<Self, DecompositionError> {
        mode.validate()?;
        Ok(Self {
            system,
            boundary,
            mode,
            last_eval: None,
            cache: None,
        })
    }

    /// Construct a decomposed periodic force provider accelerated by `BD-119`'s `O(N)`
    /// [`CellVerletList`] and precomputed Ewald wavevectors (preserving bit-for-bit C1
    /// thread-count invariance across `1..=8` threads).
    pub fn with_neighbour_list(
        system: &'a AllAtomSystem,
        boundary: BoundaryCondition,
        mode: DecompositionMode,
        skin: f64,
    ) -> Result<Self, NeighbourError> {
        if let Err(DecompositionError::InvalidThreadCount { requested, max }) = mode.validate() {
            return Err(NeighbourError::InvalidThreadCount { requested, max });
        }
        let BoundaryCondition::Periodic(box_dims) = boundary else {
            return Err(NeighbourError::InvalidGeometry(
                "CellVerletList requires periodic boundary conditions".to_owned(),
            ));
        };
        if !box_dims.iter().all(|&l| l.is_finite() && l > 0.0) {
            return Err(NeighbourError::InvalidGeometry(format!(
                "periodic box dimensions must be finite and positive, got {box_dims:?}"
            )));
        }
        let Some(rc) = system.short_range_cutoff() else {
            return Err(NeighbourError::InvalidGeometry(
                "CellVerletList requires a finite short-range cutoff (Ewald or DampedCutoff)"
                    .to_owned(),
            ));
        };
        let nlist = CellVerletList::new(rc, skin)?;
        let min_box = box_dims[0].min(box_dims[1]).min(box_dims[2]);
        if rc + skin >= 0.5 * min_box {
            return Err(NeighbourError::InvalidGeometry(format!(
                "cutoff + skin ({}) must be strictly less than 0.5 * min(box_dims) ({})",
                rc + skin,
                0.5 * min_box
            )));
        }
        let all_exclusions = system.topology.exclusions.all_excluded_and_14();
        let wavevectors = match system.electrostatics {
            ElectrostaticsScheme::Ewald {
                alpha,
                k_max,
                coulomb_constant,
                ..
            } => Some(build_ewald_wavevectors(
                box_dims,
                alpha,
                k_max,
                coulomb_constant,
            )),
            _ => None,
        };
        Ok(Self {
            system,
            boundary,
            mode,
            last_eval: None,
            cache: Some(DecomposedNeighbourCache {
                nlist,
                all_exclusions,
                wavevectors,
            }),
        })
    }

    /// Current Verlet neighbour-list rebuild epoch (`0` when running exhaustive all-pairs).
    #[must_use]
    pub fn neighbour_epoch(&self) -> u64 {
        self.cache.as_ref().map_or(0, |c| c.nlist.epoch)
    }
}

impl ForceProvider for DecomposedAllAtomProvider<'_> {
    fn compute_forces(&mut self, positions: &[[f64; 3]], forces: &mut [[f64; 3]]) -> f64 {
        let eval = if let Some(cache) = self.cache.as_mut() {
            let BoundaryCondition::Periodic(box_dims) = self.boundary else {
                unreachable!("neighbour list validated periodic boundary");
            };
            cache
                .nlist
                .maybe_rebuild(
                    positions,
                    box_dims,
                    &cache.all_exclusions,
                    self.mode.threads(),
                )
                .expect("validated periodic neighbour list rebuild");
            evaluate_all_atom_decomposed_with_pairs(
                self.system,
                positions,
                self.boundary,
                AllAtomTermMask::ALL,
                self.mode,
                Some(&cache.nlist.pairs),
                cache.wavevectors.as_deref(),
            )
            .expect("mode validated in constructor")
        } else {
            evaluate_all_atom_decomposed(
                self.system,
                positions,
                self.boundary,
                AllAtomTermMask::ALL,
                self.mode,
            )
            .expect("mode validated in constructor")
        };
        let u = eval.total_potential();
        forces.copy_from_slice(&eval.forces);
        self.last_eval = Some(eval);
        u
    }

    fn periodic_box(&self) -> Option<[f64; 3]> {
        self.boundary.periodic_box()
    }
}

/// Summary of a short deterministic trajectory run under a [`DecompositionMode`] (`BD-188.05`).
#[derive(Clone, Debug, PartialEq)]
pub struct TrajectoryDigest {
    pub positions: Vec<[f64; 3]>,
    pub velocities: Vec<[f64; 3]>,
    pub forces: Vec<[f64; 3]>,
    pub potential_energy: f64,
    pub total_energy: f64,
    pub blake3_digest: String,
}

/// Run `steps` Velocity-Verlet steps at `dt` under `mode` and return full state + bitwise BLAKE3
/// digest of `(positions, velocities, forces, potential_energy, total_energy)`.
pub fn run_trajectory_with_mode(
    sys: &AllAtomSystem,
    initial_positions: &[[f64; 3]],
    initial_velocities: &[[f64; 3]],
    boundary: BoundaryCondition,
    dt: f64,
    steps: usize,
    mode: DecompositionMode,
) -> Result<TrajectoryDigest, DecompositionError> {
    let mut provider = DecomposedAllAtomProvider::try_new(sys, boundary, mode)?;
    let mut pos = initial_positions.to_vec();
    let mut vel = initial_velocities.to_vec();
    let masses = sys.topology.masses();
    let mut vv = VelocityVerlet::initialize(dt, &pos, &mut provider);
    for _ in 0..steps {
        vv.step(&mut pos, &mut vel, &masses, &mut provider);
    }
    let total_energy = vv.total_energy(&vel, &masses);
    let potential_energy = vv.history.potential_energy;
    let forces = vv.history.last_forces;

    let mut bytes = Vec::with_capacity((pos.len() * 9 + 2) * 8);
    bytes.extend_from_slice(&potential_energy.to_bits().to_le_bytes());
    bytes.extend_from_slice(&total_energy.to_bits().to_le_bytes());
    for p in &pos {
        for &c in p {
            bytes.extend_from_slice(&c.to_bits().to_le_bytes());
        }
    }
    for v in &vel {
        for &c in v {
            bytes.extend_from_slice(&c.to_bits().to_le_bytes());
        }
    }
    for f in &forces {
        for &c in f {
            bytes.extend_from_slice(&c.to_bits().to_le_bytes());
        }
    }
    let blake3_digest = b3::digest(&bytes);
    Ok(TrajectoryDigest {
        positions: pos,
        velocities: vel,
        forces,
        potential_energy,
        total_energy,
        blake3_digest,
    })
}

/// Compare two [`TrajectoryDigest`] values bit-for-bit, returning `Ok(())` if identical or
/// `Err(description)` naming the first differing field/atom/value (`BD-188.05`).
pub fn compare_trajectories_bitwise(
    reference: &TrajectoryDigest,
    candidate: &TrajectoryDigest,
) -> Result<(), String> {
    if reference.potential_energy.to_bits() != candidate.potential_energy.to_bits() {
        return Err(format!(
            "potential_energy differs: ref={:.17e} ({:#018x}) vs cand={:.17e} ({:#018x})",
            reference.potential_energy,
            reference.potential_energy.to_bits(),
            candidate.potential_energy,
            candidate.potential_energy.to_bits()
        ));
    }
    if reference.total_energy.to_bits() != candidate.total_energy.to_bits() {
        return Err(format!(
            "total_energy differs: ref={:.17e} ({:#018x}) vs cand={:.17e} ({:#018x})",
            reference.total_energy,
            reference.total_energy.to_bits(),
            candidate.total_energy,
            candidate.total_energy.to_bits()
        ));
    }
    for (idx, (a, b)) in reference
        .forces
        .iter()
        .zip(candidate.forces.iter())
        .enumerate()
    {
        for axis in 0..3 {
            if a[axis].to_bits() != b[axis].to_bits() {
                return Err(format!(
                    "force[{idx}][{axis}] differs: ref={:.17e} ({:#018x}) vs cand={:.17e} ({:#018x})",
                    a[axis],
                    a[axis].to_bits(),
                    b[axis],
                    b[axis].to_bits()
                ));
            }
        }
    }
    for (idx, (a, b)) in reference
        .positions
        .iter()
        .zip(candidate.positions.iter())
        .enumerate()
    {
        for axis in 0..3 {
            if a[axis].to_bits() != b[axis].to_bits() {
                return Err(format!(
                    "position[{idx}][{axis}] differs: ref={:.17e} ({:#018x}) vs cand={:.17e} ({:#018x})",
                    a[axis],
                    a[axis].to_bits(),
                    b[axis],
                    b[axis].to_bits()
                ));
            }
        }
    }
    for (idx, (a, b)) in reference
        .velocities
        .iter()
        .zip(candidate.velocities.iter())
        .enumerate()
    {
        for axis in 0..3 {
            if a[axis].to_bits() != b[axis].to_bits() {
                return Err(format!(
                    "velocity[{idx}][{axis}] differs: ref={:.17e} ({:#018x}) vs cand={:.17e} ({:#018x})",
                    a[axis],
                    a[axis].to_bits(),
                    b[axis],
                    b[axis].to_bits()
                ));
            }
        }
    }
    if reference.blake3_digest != candidate.blake3_digest {
        return Err(format!(
            "digest differs: ref={} vs cand={}",
            reference.blake3_digest, candidate.blake3_digest
        ));
    }
    Ok(())
}

fn parallel_map<T, R, F>(items: &[T], threads: usize, f: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> R + Sync,
{
    let len = items.len();
    if len == 0 {
        return Vec::new();
    }
    if threads <= 1 || len < 2 {
        return items.iter().map(f).collect();
    }
    let f_ref = &f;
    let chunks: Vec<Vec<R>> = std::thread::scope(|s| {
        let mut handles = Vec::with_capacity(threads);
        for tid in 0..threads {
            let (start, end) = chunk_range(len, threads, tid);
            if start >= end {
                continue;
            }
            let slice = &items[start..end];
            handles.push(s.spawn(move || slice.iter().map(f_ref).collect::<Vec<R>>()));
        }
        handles
            .into_iter()
            .map(|h| h.join().expect("parallel_map worker panicked"))
            .collect()
    });
    let mut out = Vec::with_capacity(len);
    for mut chunk in chunks {
        out.append(&mut chunk);
    }
    out
}

#[inline]
const fn chunk_range(len: usize, threads: usize, tid: usize) -> (usize, usize) {
    if len == 0 || threads == 0 {
        return (0, 0);
    }
    let chunk = len.div_ceil(threads);
    let start = tid * chunk;
    if start >= len {
        return (len, len);
    }
    let end = start + chunk;
    if end > len { (start, len) } else { (start, end) }
}

#[inline]
fn add_in_place(dst: &mut [f64; 3], src: [f64; 3]) {
    dst[0] += src[0];
    dst[1] += src[1];
    dst[2] += src[2];
}

#[inline]
fn sub_in_place(dst: &mut [f64; 3], src: [f64; 3]) {
    dst[0] -= src[0];
    dst[1] -= src[1];
    dst[2] -= src[2];
}

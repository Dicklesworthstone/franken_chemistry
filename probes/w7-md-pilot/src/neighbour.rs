//! Parallel cell-linked Verlet neighbour list with skin, half-skin rebuild trigger, epoch counter,
//! and strict RULE 1.1 `<= 8` thread cap (`BD-119.03`; §17.1; `C099`).
//!
//! Uses `std::thread::scope` exclusively (never `std::env::set_var` after startup; zero external
//! crates) and produces a canonical sorted ascending pair list `(i, j)` with `i < j` that is
//! bit-for-bit identical across `1..=8` threads and matches exhaustive brute-force search.

#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::fmt;

use crate::system::{min_image_vec, wrap_coord};

/// Maximum threads permitted under RULE 1.1 (`<= 8` cores).
pub const MAX_THREADS: usize = 8;

/// Error returned by [`CellVerletList`] configuration or rebuild.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NeighbourError {
    /// Thread count outside `1..=8` (RULE 1.1 violation).
    InvalidThreadCount { requested: usize, max: usize },
    /// Non-positive cutoff, negative skin, or box violating minimum-image convention.
    InvalidGeometry(String),
}

impl fmt::Display for NeighbourError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidThreadCount { requested, max } => write!(
                f,
                "requested thread count {requested} outside RULE 1.1 cap 1..={max}"
            ),
            Self::InvalidGeometry(msg) => write!(f, "invalid neighbour-list geometry: {msg}"),
        }
    }
}

impl std::error::Error for NeighbourError {}

/// Canonical cell-linked Verlet neighbour list with skin and epoch counter.
#[derive(Clone, Debug, PartialEq)]
pub struct CellVerletList {
    pub rc: f64,
    pub skin: f64,
    pub epoch: u64,
    pub pairs: Vec<(u32, u32)>,
    pub ref_positions: Vec<[f64; 3]>,
}

impl CellVerletList {
    /// Create an unbuilt Verlet list with cutoff `rc` and buffer `skin`.
    pub fn new(rc: f64, skin: f64) -> Result<Self, NeighbourError> {
        if !rc.is_finite() || rc <= 0.0 {
            return Err(NeighbourError::InvalidGeometry(format!(
                "cutoff rc={rc} must be positive and finite"
            )));
        }
        if !skin.is_finite() || skin < 0.0 {
            return Err(NeighbourError::InvalidGeometry(format!(
                "skin={skin} must be non-negative and finite"
            )));
        }
        Ok(Self {
            rc,
            skin,
            epoch: 0,
            pairs: Vec::new(),
            ref_positions: Vec::new(),
        })
    }

    /// Reconstruct list state directly from checkpoint data (`BD-119.05`).
    pub fn restore_checkpoint(
        &mut self,
        epoch: u64,
        ref_positions: Vec<[f64; 3]>,
        positions: &[[f64; 3]],
        box_dims: [f64; 3],
        exclusions: &BTreeSet<(usize, usize)>,
        threads: usize,
    ) -> Result<(), NeighbourError> {
        if positions.len() != ref_positions.len() {
            return Err(NeighbourError::InvalidGeometry(format!(
                "restore_checkpoint length mismatch: positions={} vs ref_positions={}",
                positions.len(),
                ref_positions.len()
            )));
        }
        // Build the exact pair set corresponding to `ref_positions` without changing `epoch`.
        let saved_epoch = epoch;
        self.rebuild(ref_positions.as_slice(), box_dims, exclusions, threads)?;
        self.epoch = saved_epoch;
        self.ref_positions = ref_positions;
        Ok(())
    }

    /// Maximum periodic displacement of any particle from its reference position at the last rebuild.
    #[must_use]
    pub fn max_displacement(&self, positions: &[[f64; 3]], box_dims: [f64; 3]) -> f64 {
        if self.ref_positions.len() != positions.len() {
            return f64::INFINITY;
        }
        let mut max_d2 = 0.0_f64;
        for (&r, &r0) in positions.iter().zip(self.ref_positions.iter()) {
            let d = min_image_vec(r, r0, box_dims);
            let d2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
            if d2 > max_d2 {
                max_d2 = d2;
            }
        }
        max_d2.sqrt()
    }

    /// Returns `true` iff the list has never been built or any particle moved strictly more than
    /// `0.5 * skin` since the last rebuild (`BD-119.03`).
    #[must_use]
    pub fn needs_rebuild(&self, positions: &[[f64; 3]], box_dims: [f64; 3]) -> bool {
        if self.epoch == 0 || self.ref_positions.len() != positions.len() {
            return true;
        }
        let half_skin = 0.5 * self.skin;
        self.max_displacement(positions, box_dims) > half_skin
    }

    /// Rebuild only if [`Self::needs_rebuild`] is `true`; returns `Ok(true)` if rebuilt.
    pub fn maybe_rebuild(
        &mut self,
        positions: &[[f64; 3]],
        box_dims: [f64; 3],
        exclusions: &BTreeSet<(usize, usize)>,
        threads: usize,
    ) -> Result<bool, NeighbourError> {
        if self.needs_rebuild(positions, box_dims) {
            self.rebuild(positions, box_dims, exclusions, threads)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Build the canonical sorted pair list `(i, j)` (`i < j`, `r_ij <= rc + skin`, excluding
    /// bonded exclusions) in parallel using `threads` (`1..=MAX_THREADS`) via `std::thread::scope`.
    pub fn rebuild(
        &mut self,
        positions: &[[f64; 3]],
        box_dims: [f64; 3],
        exclusions: &BTreeSet<(usize, usize)>,
        threads: usize,
    ) -> Result<(), NeighbourError> {
        if !(1..=MAX_THREADS).contains(&threads) {
            return Err(NeighbourError::InvalidThreadCount {
                requested: threads,
                max: MAX_THREADS,
            });
        }
        if !box_dims.iter().all(|&l| l.is_finite() && l > 0.0) {
            return Err(NeighbourError::InvalidGeometry(format!(
                "box_dims {box_dims:?} must be positive and finite"
            )));
        }
        let r_list = self.rc + self.skin;
        let min_l = box_dims[0].min(box_dims[1]).min(box_dims[2]);
        if r_list >= 0.5 * min_l {
            return Err(NeighbourError::InvalidGeometry(format!(
                "r_list={r_list} >= 0.5 * min(box_dims)={} violates minimum-image convention",
                0.5 * min_l
            )));
        }
        let n = positions.len();
        if n > u32::MAX as usize {
            return Err(NeighbourError::InvalidGeometry(format!(
                "site count {n} exceeds u32::MAX"
            )));
        }
        let r_list2 = r_list * r_list;

        let nc = [
            ((box_dims[0] / r_list).floor() as usize).max(1),
            ((box_dims[1] / r_list).floor() as usize).max(1),
            ((box_dims[2] / r_list).floor() as usize).max(1),
        ];
        let use_cells = nc[0] >= 3 && nc[1] >= 3 && nc[2] >= 3;

        let (cell_offsets, cell_atoms) = if use_cells {
            let n_cells = nc[0] * nc[1] * nc[2];
            let mut counts = vec![0usize; n_cells];
            let mut atom_cell = vec![0usize; n];
            for (i, &p) in positions.iter().enumerate() {
                let cx = cell_index(p[0], box_dims[0], nc[0]);
                let cy = cell_index(p[1], box_dims[1], nc[1]);
                let cz = cell_index(p[2], box_dims[2], nc[2]);
                let cid = (cx * nc[1] + cy) * nc[2] + cz;
                atom_cell[i] = cid;
                counts[cid] += 1;
            }
            let mut offsets = vec![0usize; n_cells + 1];
            for c in 0..n_cells {
                offsets[c + 1] = offsets[c] + counts[c];
            }
            let mut cursor = offsets[..n_cells].to_vec();
            let mut atoms = vec![0u32; n];
            for (i, &cid) in atom_cell.iter().enumerate() {
                atoms[cursor[cid]] = u32::try_from(i).unwrap_or(0);
                cursor[cid] += 1;
            }
            (offsets, atoms)
        } else {
            (Vec::new(), Vec::new())
        };

        let build_chunk = |start: usize, end: usize| -> Vec<(u32, u32)> {
            let mut local_pairs = Vec::new();
            let mut js = Vec::new();
            for i in start..end {
                let pi = positions[i];
                let iu = u32::try_from(i).unwrap_or(0);
                js.clear();
                if use_cells {
                    let cx = cell_index(pi[0], box_dims[0], nc[0]);
                    let cy = cell_index(pi[1], box_dims[1], nc[1]);
                    let cz = cell_index(pi[2], box_dims[2], nc[2]);
                    for dx in [nc[0] - 1, 0, 1] {
                        let nx = (cx + dx) % nc[0];
                        for dy in [nc[1] - 1, 0, 1] {
                            let ny = (cy + dy) % nc[1];
                            for dz in [nc[2] - 1, 0, 1] {
                                let nz = (cz + dz) % nc[2];
                                let cid = (nx * nc[1] + ny) * nc[2] + nz;
                                for &ju in &cell_atoms[cell_offsets[cid]..cell_offsets[cid + 1]] {
                                    let j = ju as usize;
                                    if j <= i || exclusions.contains(&(i, j)) {
                                        continue;
                                    }
                                    let d = min_image_vec(pi, positions[j], box_dims);
                                    if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] <= r_list2 {
                                        js.push(ju);
                                    }
                                }
                            }
                        }
                    }
                    js.sort_unstable();
                    for &ju in &js {
                        local_pairs.push((iu, ju));
                    }
                } else {
                    for (j, &pj) in positions.iter().enumerate().skip(i + 1) {
                        if exclusions.contains(&(i, j)) {
                            continue;
                        }
                        let d = min_image_vec(pi, pj, box_dims);
                        if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] <= r_list2 {
                            local_pairs.push((iu, u32::try_from(j).unwrap_or(0)));
                        }
                    }
                }
            }
            local_pairs
        };

        let chunk_results: Vec<Vec<(u32, u32)>> = if threads == 1 || n < 2 {
            vec![build_chunk(0, n)]
        } else {
            let chunk_size = n.div_ceil(threads);
            std::thread::scope(|s| {
                let mut handles = Vec::with_capacity(threads);
                for t in 0..threads {
                    let start = t * chunk_size;
                    if start >= n {
                        break;
                    }
                    let end = (start + chunk_size).min(n);
                    handles.push(s.spawn(move || build_chunk(start, end)));
                }
                handles
                    .into_iter()
                    .map(|h| h.join().expect("neighbour list worker panicked"))
                    .collect()
            })
        };

        let total_pairs: usize = chunk_results.iter().map(Vec::len).sum();
        self.pairs.clear();
        self.pairs.reserve(total_pairs);
        for chunk in chunk_results {
            self.pairs.extend_from_slice(&chunk);
        }
        self.ref_positions.clear();
        self.ref_positions.extend_from_slice(positions);
        self.epoch = self.epoch.wrapping_add(1);
        Ok(())
    }
}

/// Brute-force reference pair list `(i, j)` (`i < j`, `r_ij <= rc + skin`, skipping exclusions)
/// for verifying [`CellVerletList`] exact parity.
#[must_use]
pub fn brute_force_pairs(
    positions: &[[f64; 3]],
    box_dims: [f64; 3],
    rc: f64,
    skin: f64,
    exclusions: &BTreeSet<(usize, usize)>,
) -> Vec<(u32, u32)> {
    let r_list = rc + skin;
    let r_list2 = r_list * r_list;
    let n = positions.len();
    let mut out = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            if exclusions.contains(&(i, j)) {
                continue;
            }
            let d = min_image_vec(positions[i], positions[j], box_dims);
            if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] <= r_list2 {
                out.push((
                    u32::try_from(i).unwrap_or(0),
                    u32::try_from(j).unwrap_or(0),
                ));
            }
        }
    }
    out
}

#[inline]
fn cell_index(coord: f64, box_l: f64, nc: usize) -> usize {
    let w = wrap_coord(coord, box_l);
    ((w * (nc as f64) / box_l) as usize).min(nc - 1)
}

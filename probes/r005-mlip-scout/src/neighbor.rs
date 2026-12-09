//! Deterministic open-boundary and periodic orthorhombic cell-linked neighbor list (`FW-55.02`).
//!
//! Guarantees:
//! - Strictly refuses any periodic cell axis `L_d < 2 * r_cut` so the minimum-image convention
//!   (MIC) is exact (at most one image per neighbor pair inside `r_cut`).
//! - Uses integer cell binning (`O(N)` scaling for large boxes) with a sorted per-atom neighbor
//!   order (`j` ascending) so floating-point reductions are invariant to spatial bin ordering
//!   and thread count (`1t == 8t` bitwise).
//! - Refuses overlapping atom pairs (`d < 1e-8 Ang`) and non-finite coordinates/cell lengths.

use std::collections::BTreeMap;

use crate::potential::PotentialError;

/// One directed neighbor entry `(i -> j)` with displacement `r_ij = R_j - R_i` (after MIC if PBC).
#[derive(Clone, Copy, Debug)]
pub struct NeighborEntry {
    /// Neighbor atom index `j != i`.
    pub j: usize,
    /// Minimum-image displacement `R_j - R_i` in Angstrom.
    pub dr: [f64; 3],
    /// Euclidean distance `||dr||` in Angstrom (`0 < d < r_cut`).
    pub dist: f64,
    /// Reciprocal distance `1.0 / dist` in Angstrom⁻¹.
    pub inv_dist: f64,
    /// Unit vector `dr / dist`.
    pub unit: [f64; 3],
}

/// CSR-style deterministic directed neighbor list for all atoms `0..n_atoms`.
#[derive(Clone, Debug)]
pub struct NeighborList {
    pub n_atoms: usize,
    pub r_cut: f64,
    pub cell_ang: Option<[f64; 3]>,
    /// Row offsets of length `n_atoms + 1`.
    pub offsets: Vec<usize>,
    /// Directed neighbor entries, sorted strictly by ascending `j` within each atom's slice.
    pub entries: Vec<NeighborEntry>,
}

impl NeighborList {
    /// Directed neighbors of atom `i`, sorted by ascending `j`.
    #[inline]
    #[must_use]
    pub fn neighbors(&self, i: usize) -> &[NeighborEntry] {
        &self.entries[self.offsets[i]..self.offsets[i + 1]]
    }
}

/// Minimum allowed interatomic separation in Angstrom (guards `1/d` blow-up).
const MIN_SEPARATION_ANG: f64 = 1.0e-8;

/// Build a deterministic cell-linked neighbor list for `coords_ang` (Angstrom) within cutoff
/// `r_cut > 0`.
///
/// When `cell_ang = Some([lx, ly, lz])`, enforces `lx >= 2 * r_cut`, `ly >= 2 * r_cut`,
/// `lz >= 2 * r_cut` (minimum-image convention requirement) and wraps displacements into
/// `[-L/2, L/2]`.
pub fn build_neighbor_list(
    coords_ang: &[[f64; 3]],
    r_cut: f64,
    cell_ang: Option<[f64; 3]>,
) -> Result<NeighborList, PotentialError> {
    if !r_cut.is_finite() || r_cut <= 0.0 {
        return Err(PotentialError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("neighbor cutoff r_cut={r_cut} must be finite and > 0"),
            "Provide a strictly positive cutoff radius in Angstrom.",
        ));
    }
    for (i, r) in coords_ang.iter().enumerate() {
        if !r[0].is_finite() || !r[1].is_finite() || !r[2].is_finite() {
            return Err(PotentialError::new(
                "FCHEM-NUM-NONFINITE",
                format!("non-finite coordinate for atom {i}: {r:?}"),
                "Supply finite Cartesian coordinates.",
            ));
        }
    }

    let n = coords_ang.len();
    if let Some(cell) = cell_ang {
        let min_box = 2.0 * r_cut;
        for (ax, &len) in cell.iter().enumerate() {
            if !len.is_finite() || len <= 0.0 {
                return Err(PotentialError::new(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!("periodic cell axis {ax} length {len} must be finite and > 0"),
                    "Provide positive orthorhombic box lengths in Angstrom.",
                ));
            }
            if len < min_box {
                return Err(PotentialError::new(
                    "FCHEM-RUNG-MLIP-PBC-BOX-TOO-SMALL",
                    format!(
                        "periodic cell axis {ax} length {len:.6} A < 2 * r_cut ({min_box:.6} A); minimum-image convention invalid"
                    ),
                    "Expand the simulation cell or supercell so every axis satisfies L >= 2 * r_cut.",
                ));
            }
        }
    }

    if n == 0 {
        return Ok(NeighborList {
            n_atoms: 0,
            r_cut,
            cell_ang,
            offsets: vec![0],
            entries: Vec::new(),
        });
    }

    let rc2 = r_cut * r_cut;
    let min_sep2 = MIN_SEPARATION_ANG * MIN_SEPARATION_ANG;
    let mut per_atom: Vec<Vec<NeighborEntry>> = vec![Vec::new(); n];

    match cell_ang {
        Some(cell) => {
            // Periodic orthorhombic cell-linked grid with nc_d = floor(L_d / r_cut) >= 2.
            let nc = [
                ((cell[0] / r_cut).floor() as usize).clamp(2, 64),
                ((cell[1] / r_cut).floor() as usize).clamp(2, 64),
                ((cell[2] / r_cut).floor() as usize).clamp(2, 64),
            ];
            let inv_cell_w = [
                (nc[0] as f64) / cell[0],
                (nc[1] as f64) / cell[1],
                (nc[2] as f64) / cell[2],
            ];
            let total_cells = nc[0] * nc[1] * nc[2];
            let mut head = vec![usize::MAX; total_cells];
            let mut next = vec![usize::MAX; n];
            let mut atom_cell = vec![[0usize; 3]; n];
            let mut wrapped_coords = vec![[0.0_f64; 3]; n];

            for (i, r) in coords_ang.iter().enumerate() {
                let mut c = [0usize; 3];
                let mut w = [0.0_f64; 3];
                for d in 0..3 {
                    let wrapped = r[d].rem_euclid(cell[d]);
                    w[d] = wrapped;
                    let mut idx = (wrapped * inv_cell_w[d]).floor() as usize;
                    if idx >= nc[d] {
                        idx = nc[d] - 1;
                    }
                    c[d] = idx;
                }
                wrapped_coords[i] = w;
                atom_cell[i] = c;
                let flat = (c[0] * nc[1] + c[1]) * nc[2] + c[2];
                next[i] = head[flat];
                head[flat] = i;
            }

            for i in 0..n {
                let ci = atom_cell[i];
                let wi = wrapped_coords[i];
                // When nc[d] == 2, offsets {-1, 0, +1} mod 2 would visit the neighbor cell twice;
                // restrict to unique offsets per axis!
                let ox_lim: &[isize] = if nc[0] == 2 { &[0, 1] } else { &[-1, 0, 1] };
                let oy_lim: &[isize] = if nc[1] == 2 { &[0, 1] } else { &[-1, 0, 1] };
                let oz_lim: &[isize] = if nc[2] == 2 { &[0, 1] } else { &[-1, 0, 1] };

                for &ox in ox_lim {
                    let nx = ((ci[0] as isize + ox).rem_euclid(nc[0] as isize)) as usize;
                    for &oy in oy_lim {
                        let ny = ((ci[1] as isize + oy).rem_euclid(nc[1] as isize)) as usize;
                        for &oz in oz_lim {
                            let nz = ((ci[2] as isize + oz).rem_euclid(nc[2] as isize)) as usize;
                            let flat = (nx * nc[1] + ny) * nc[2] + nz;
                            let mut j = head[flat];
                            while j != usize::MAX {
                                if j != i {
                                    let wj = wrapped_coords[j];
                                    let mut dr = [wj[0] - wi[0], wj[1] - wi[1], wj[2] - wi[2]];
                                    for d in 0..3 {
                                        dr[d] -= cell[d] * (dr[d] / cell[d]).round();
                                    }
                                    let d2 = dr[0] * dr[0] + dr[1] * dr[1] + dr[2] * dr[2];
                                    if !d2.is_finite() {
                                        return Err(PotentialError::new(
                                            "FCHEM-NUM-NONFINITE",
                                            format!("non-finite PBC pair distance between atoms {i} and {j}"),
                                            "Verify atomic coordinates and cell lengths are finite.",
                                        ));
                                    }
                                    if d2 < min_sep2 {
                                        return Err(PotentialError::new(
                                            "FCHEM-NUM-SINGULAR-GEOMETRY",
                                            format!(
                                                "atoms {i} and {j} overlap under PBC (d = {:.3e} A < {MIN_SEPARATION_ANG:.1e} A)",
                                                d2.sqrt()
                                            ),
                                            "Separate overlapping atoms before evaluation.",
                                        ));
                                    }
                                    if d2 < rc2 {
                                        let dist = d2.sqrt();
                                        let inv_dist = 1.0 / dist;
                                        per_atom[i].push(NeighborEntry {
                                            j,
                                            dr,
                                            dist,
                                            inv_dist,
                                            unit: [
                                                dr[0] * inv_dist,
                                                dr[1] * inv_dist,
                                                dr[2] * inv_dist,
                                            ],
                                        });
                                    }
                                }
                                j = next[j];
                            }
                        }
                    }
                }
            }
        }
        None => {
            // Open-boundary sparse deterministic cell-linked list via BTreeMap (handles huge
            // empty gaps without O(volume) allocation; O(N) for clustered systems).
            let inv_rc = 1.0 / r_cut;
            let mut bins: BTreeMap<[i64; 3], Vec<usize>> = BTreeMap::new();
            let mut atom_bin = vec![[0i64; 3]; n];
            for (i, r) in coords_ang.iter().enumerate() {
                let bx = (r[0] * inv_rc).floor();
                let by = (r[1] * inv_rc).floor();
                let bz = (r[2] * inv_rc).floor();
                if !bx.is_finite()
                    || !by.is_finite()
                    || !bz.is_finite()
                    || bx.abs() > 1.0e12
                    || by.abs() > 1.0e12
                    || bz.abs() > 1.0e12
                {
                    return Err(PotentialError::new(
                        "FCHEM-NUM-NONFINITE",
                        format!("atom {i} coordinate magnitude exceeds spatial bin range: {r:?}"),
                        "Center molecular coordinates near the origin.",
                    ));
                }
                let key = [bx as i64, by as i64, bz as i64];
                atom_bin[i] = key;
                bins.entry(key).or_default().push(i);
            }
            for i in 0..n {
                let bi = atom_bin[i];
                let ri = coords_ang[i];
                for ox in -1..=1_i64 {
                    for oy in -1..=1_i64 {
                        for oz in -1..=1_i64 {
                            let key = [bi[0] + ox, bi[1] + oy, bi[2] + oz];
                            if let Some(bucket) = bins.get(&key) {
                                for &j in bucket {
                                    if j == i {
                                        continue;
                                    }
                                    let rj = coords_ang[j];
                                    let dr = [rj[0] - ri[0], rj[1] - ri[1], rj[2] - ri[2]];
                                    let d2 = dr[0] * dr[0] + dr[1] * dr[1] + dr[2] * dr[2];
                                    if d2 < min_sep2 {
                                        return Err(PotentialError::new(
                                            "FCHEM-NUM-SINGULAR-GEOMETRY",
                                            format!(
                                                "atoms {i} and {j} overlap (d = {:.3e} A < {MIN_SEPARATION_ANG:.1e} A)",
                                                d2.sqrt()
                                            ),
                                            "Separate overlapping atoms before evaluation.",
                                        ));
                                    }
                                    if d2 < rc2 {
                                        let dist = d2.sqrt();
                                        let inv_dist = 1.0 / dist;
                                        per_atom[i].push(NeighborEntry {
                                            j,
                                            dr,
                                            dist,
                                            inv_dist,
                                            unit: [
                                                dr[0] * inv_dist,
                                                dr[1] * inv_dist,
                                                dr[2] * inv_dist,
                                            ],
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Sort each atom's neighbors strictly by ascending `j` for deterministic reductions.
    let mut offsets = Vec::with_capacity(n + 1);
    offsets.push(0);
    let mut total_entries = 0usize;
    for row in &mut per_atom {
        row.sort_unstable_by_key(|e| e.j);
        total_entries += row.len();
        offsets.push(total_entries);
    }
    let mut entries = Vec::with_capacity(total_entries);
    for row in per_atom {
        entries.extend(row);
    }

    Ok(NeighborList {
        n_atoms: n,
        r_cut,
        cell_ang,
        offsets,
        entries,
    })
}

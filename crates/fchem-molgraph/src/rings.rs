//! Ring perception: bridges, a minimum cycle basis and ring membership (BD-036.03).
//!
//! FD-20 (`fnx-algorithms` `minimum_cycle_basis`) is not linked: it is outside this build's
//! allowed dependency set and its admission receipt (BD-005) does not exist. This module is
//! the plan's §41.3 fallback, "in-house ring perception", behind the same API. It uses
//! Horton's candidate set with greedy GF(2) elimination, which yields a minimum cycle basis.
//!
//! Hydrogen vertices and attachment sites are never ring members. Invariant under atom
//! relabelling: the basis size (E − V + C over heavy atoms), the sorted ring-size list and
//! ring membership. When several minimum bases exist (cubane), which one is returned may
//! follow input order; nothing identity-bearing reads the particular cycles.

use crate::graph::MolGraph;
use std::collections::{BTreeSet, VecDeque};

/// One ring of the basis: atoms in cyclic order (starting at the lowest index) and bonds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ring {
    pub atoms: Vec<usize>,
    pub bonds: Vec<usize>,
}

/// Ring perception result for one graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingInfo {
    basis: Vec<Ring>,
    atom_in_ring: Vec<bool>,
    bond_in_ring: Vec<bool>,
    expected_basis_size: usize,
}

impl RingInfo {
    pub fn basis(&self) -> &[Ring] {
        &self.basis
    }

    pub fn basis_size(&self) -> usize {
        self.basis.len()
    }

    /// E − V + C over the heavy-atom subgraph; equals `basis_size()`.
    pub fn cyclomatic_number(&self) -> usize {
        self.expected_basis_size
    }

    pub fn is_ring_atom(&self, vertex: usize) -> bool {
        self.atom_in_ring.get(vertex).copied().unwrap_or(false)
    }

    pub fn is_ring_bond(&self, bond: usize) -> bool {
        self.bond_in_ring.get(bond).copied().unwrap_or(false)
    }

    pub fn ring_atoms(&self) -> Vec<usize> {
        (0..self.atom_in_ring.len())
            .filter(|&v| self.atom_in_ring[v])
            .collect()
    }

    /// Sorted sizes of the basis rings (identical for every minimum cycle basis).
    pub fn ring_sizes(&self) -> Vec<usize> {
        let mut sizes: Vec<usize> = self.basis.iter().map(|ring| ring.atoms.len()).collect();
        sizes.sort_unstable();
        sizes
    }
}

/// Heavy-atom adjacency: `(neighbour, bond index)` for bonds between two heavy atoms.
pub(crate) fn heavy_adjacency(graph: &MolGraph) -> Vec<Vec<(usize, usize)>> {
    let heavy: Vec<bool> = graph.vertices().iter().map(|v| v.is_heavy_atom()).collect();
    (0..graph.vertex_count())
        .map(|v| {
            if !heavy[v] {
                return Vec::new();
            }
            graph
                .neighbors(v)
                .iter()
                .copied()
                .filter(|(w, _)| heavy[*w])
                .collect()
        })
        .collect()
}

/// Bridges (bonds on no cycle) of the given adjacency, by iterative Tarjan low-link.
pub(crate) fn bridges(adj: &[Vec<(usize, usize)>], bond_count: usize) -> Vec<bool> {
    let n = adj.len();
    let mut is_bridge = vec![false; bond_count];
    let mut disc = vec![usize::MAX; n];
    let mut low = vec![0usize; n];
    let mut time = 0usize;
    // Frame: (vertex, bond used to enter it, next adjacency index).
    let mut stack: Vec<(usize, usize, usize)> = Vec::new();
    for start in 0..n {
        if disc[start] != usize::MAX || adj[start].is_empty() {
            continue;
        }
        disc[start] = time;
        low[start] = time;
        time += 1;
        stack.push((start, usize::MAX, 0));
        while let Some(frame) = stack.last_mut() {
            let (v, entry, next) = *frame;
            if next < adj[v].len() {
                frame.2 += 1;
                let (w, bond) = adj[v][next];
                if bond == entry {
                    continue;
                }
                if disc[w] == usize::MAX {
                    disc[w] = time;
                    low[w] = time;
                    time += 1;
                    stack.push((w, bond, 0));
                } else {
                    low[v] = low[v].min(disc[w]);
                }
            } else {
                stack.pop();
                if let Some(&(parent, _, _)) = stack.last() {
                    low[parent] = low[parent].min(low[v]);
                    if low[v] > disc[parent] {
                        is_bridge[entry] = true;
                    }
                }
            }
        }
    }
    is_bridge
}

/// Ring perception over heavy atoms.
pub fn perceive_rings(graph: &MolGraph) -> RingInfo {
    let n = graph.vertex_count();
    let m = graph.bonds().len();
    let adj = heavy_adjacency(graph);
    let is_bridge = bridges(&adj, m);

    // E - V + C over the heavy subgraph.
    let heavy_vertices = graph
        .vertices()
        .iter()
        .filter(|v| v.is_heavy_atom())
        .count();
    let mut heavy_edges = BTreeSet::new();
    for list in &adj {
        for &(_, bond) in list {
            heavy_edges.insert(bond);
        }
    }
    let components = count_components(&adj, graph);
    let expected = (heavy_edges.len() + components).saturating_sub(heavy_vertices);

    let mut bond_in_ring = vec![false; m];
    for &bond in &heavy_edges {
        bond_in_ring[bond] = !is_bridge[bond];
    }
    let mut atom_in_ring = vec![false; n];
    for bond in (0..m).filter(|&b| bond_in_ring[b]) {
        atom_in_ring[graph.bonds()[bond].a] = true;
        atom_in_ring[graph.bonds()[bond].b] = true;
    }

    let basis = if expected == 0 {
        Vec::new()
    } else {
        minimum_cycle_basis(graph, &adj, &bond_in_ring, expected)
    };
    RingInfo {
        basis,
        atom_in_ring,
        bond_in_ring,
        expected_basis_size: expected,
    }
}

fn count_components(adj: &[Vec<(usize, usize)>], graph: &MolGraph) -> usize {
    let n = adj.len();
    let mut seen = vec![false; n];
    let mut count = 0;
    for start in 0..n {
        if seen[start] || !graph.vertices()[start].is_heavy_atom() {
            continue;
        }
        count += 1;
        seen[start] = true;
        let mut stack = vec![start];
        while let Some(v) = stack.pop() {
            for &(w, _) in &adj[v] {
                if !seen[w] {
                    seen[w] = true;
                    stack.push(w);
                }
            }
        }
    }
    count
}

fn minimum_cycle_basis(
    graph: &MolGraph,
    adj: &[Vec<(usize, usize)>],
    bond_in_ring: &[bool],
    expected: usize,
) -> Vec<Ring> {
    let n = adj.len();
    let ring_bonds: Vec<usize> = (0..bond_in_ring.len())
        .filter(|&b| bond_in_ring[b])
        .collect();
    let mut column = vec![usize::MAX; bond_in_ring.len()];
    for (i, &bond) in ring_bonds.iter().enumerate() {
        column[bond] = i;
    }
    let words = ring_bonds.len().div_ceil(64);
    let ring_adj: Vec<Vec<(usize, usize)>> = adj
        .iter()
        .map(|list| {
            list.iter()
                .copied()
                .filter(|(_, bond)| bond_in_ring[*bond])
                .collect()
        })
        .collect();

    // Horton candidates.
    let mut candidates: BTreeSet<(usize, Vec<u64>)> = BTreeSet::new();
    let mut dist = vec![usize::MAX; n];
    let mut parent_bond = vec![usize::MAX; n];
    let mut parent = vec![usize::MAX; n];
    for root in 0..n {
        if ring_adj[root].is_empty() {
            continue;
        }
        dist.iter_mut().for_each(|d| *d = usize::MAX);
        dist[root] = 0;
        parent[root] = usize::MAX;
        parent_bond[root] = usize::MAX;
        let mut order = vec![root];
        let mut queue = VecDeque::from([root]);
        while let Some(v) = queue.pop_front() {
            for &(w, bond) in &ring_adj[v] {
                if dist[w] == usize::MAX {
                    dist[w] = dist[v] + 1;
                    parent[w] = v;
                    parent_bond[w] = bond;
                    order.push(w);
                    queue.push_back(w);
                }
            }
        }
        for &bond in &ring_bonds {
            let (x, y) = (graph.bonds()[bond].a, graph.bonds()[bond].b);
            if dist[x] == usize::MAX || dist[y] == usize::MAX {
                continue;
            }
            if parent_bond[x] == bond || parent_bond[y] == bond {
                continue;
            }
            let path_x = path_to_root(x, &parent);
            let path_y = path_to_root(y, &parent);
            let set_x: BTreeSet<usize> = path_x.iter().copied().collect();
            if path_y.iter().any(|v| *v != root && set_x.contains(v)) {
                continue;
            }
            let mut bits = vec![0u64; words];
            let mut toggle = |b: usize| {
                let c = column[b];
                bits[c / 64] ^= 1 << (c % 64);
            };
            toggle(bond);
            for v in path_x.iter().chain(path_y.iter()) {
                if *v != root {
                    toggle(parent_bond[*v]);
                }
            }
            let length = dist[x] + dist[y] + 1;
            candidates.insert((length, bits));
        }
    }

    // Greedy elimination over GF(2), shortest first.
    let mut reduced: Vec<(usize, Vec<u64>)> = Vec::new(); // (pivot column, row)
    let mut chosen = Vec::new();
    for (_, bits) in &candidates {
        let mut row = bits.clone();
        for (pivot, basis_row) in &reduced {
            if row[pivot / 64] >> (pivot % 64) & 1 == 1 {
                for (a, b) in row.iter_mut().zip(basis_row) {
                    *a ^= b;
                }
            }
        }
        if let Some(pivot) = first_set(&row) {
            // Keep rows reduced against the new pivot so the reduction stays a pivot test.
            for (_, basis_row) in reduced.iter_mut() {
                if basis_row[pivot / 64] >> (pivot % 64) & 1 == 1 {
                    for (a, b) in basis_row.iter_mut().zip(&row) {
                        *a ^= b;
                    }
                }
            }
            reduced.push((pivot, row));
            chosen.push(bits.clone());
            if chosen.len() == expected {
                break;
            }
        }
    }
    chosen
        .into_iter()
        .map(|bits| cycle_from_bits(graph, &bits, &ring_bonds))
        .collect()
}

fn path_to_root(mut v: usize, parent: &[usize]) -> Vec<usize> {
    let mut path = vec![v];
    while parent[v] != usize::MAX {
        v = parent[v];
        path.push(v);
    }
    path
}

fn first_set(row: &[u64]) -> Option<usize> {
    row.iter()
        .enumerate()
        .find(|(_, word)| **word != 0)
        .map(|(i, word)| i * 64 + word.trailing_zeros() as usize)
}

fn cycle_from_bits(graph: &MolGraph, bits: &[u64], ring_bonds: &[usize]) -> Ring {
    let bonds: Vec<usize> = ring_bonds
        .iter()
        .enumerate()
        .filter(|(i, _)| bits[i / 64] >> (i % 64) & 1 == 1)
        .map(|(_, &b)| b)
        .collect();
    let start = bonds
        .iter()
        .map(|&b| graph.bonds()[b].a.min(graph.bonds()[b].b))
        .min()
        .unwrap_or(0);
    let mut atoms = vec![start];
    let mut used = vec![false; bonds.len()];
    let mut current = start;
    for _ in 0..bonds.len() {
        let next = bonds.iter().enumerate().find(|(i, b)| {
            let bond = graph.bonds()[**b];
            !used[*i] && (bond.a == current || bond.b == current)
        });
        let Some((i, &b)) = next else { break };
        used[i] = true;
        current = graph.bonds()[b].other(current);
        if current != start {
            atoms.push(current);
        }
    }
    Ring { atoms, bonds }
}

/// A double bond on a ring of at most this many heavy atoms has its configuration fixed by
/// the ring, and v1 encodes none there. The stereo candidates, the SMILES reader (marks
/// across such a bond set no configuration) and the writer share this one rule.
pub(crate) const FIXED_RING_MAX: usize = 7;

/// True when bond `bond` lies on a ring of at most `FIXED_RING_MAX` heavy atoms.
pub(crate) fn in_fixed_ring(graph: &MolGraph, heavy: &[Vec<(usize, usize)>], bond: usize) -> bool {
    let b = graph.bonds()[bond];
    smallest_ring_through(heavy, b.a, b.b, bond, FIXED_RING_MAX).is_some()
}

/// The graph without double-bond configurations on bonds of a fixed ring (the reader's rule;
/// such a configuration is never hashed, see `stereo.rs`).
pub(crate) fn without_fixed_ring_configurations(graph: MolGraph) -> MolGraph {
    let heavy = heavy_adjacency(&graph);
    let keep: Vec<bool> = graph
        .double_bond_specs()
        .iter()
        .map(|spec| {
            graph
                .bond_index(spec.begin, spec.end)
                .is_none_or(|bond| !in_fixed_ring(&graph, &heavy, bond))
        })
        .collect();
    if keep.iter().all(|k| *k) {
        return graph;
    }
    let (vertices, bonds, tetrahedral, double_bonds, indeterminacy) = graph.into_parts();
    let double_bonds = double_bonds
        .into_iter()
        .zip(keep)
        .filter_map(|(spec, k)| k.then_some(spec))
        .collect();
    MolGraph::assemble(vertices, bonds, tetrahedral, double_bonds, indeterminacy)
}

/// Length of the smallest ring through bond `a`–`b` in the heavy subgraph, if it is at most
/// `max_size`; `None` when the bond is on no ring that small.
pub(crate) fn smallest_ring_through(
    adj: &[Vec<(usize, usize)>],
    a: usize,
    b: usize,
    bond: usize,
    max_size: usize,
) -> Option<usize> {
    let mut dist = vec![usize::MAX; adj.len()];
    dist[a] = 0;
    let mut queue = VecDeque::from([a]);
    while let Some(v) = queue.pop_front() {
        if dist[v] + 1 >= max_size {
            continue;
        }
        for &(w, via) in &adj[v] {
            if via == bond || dist[w] != usize::MAX {
                continue;
            }
            dist[w] = dist[v] + 1;
            if w == b {
                return Some(dist[w] + 1);
            }
            queue.push_back(w);
        }
    }
    None
}

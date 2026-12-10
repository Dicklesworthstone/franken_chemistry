//! Substructure matching under `AROMATICITY_MODEL` and `H_CONVENTION` (BD-182.02).
//!
//! All ring descriptors (`R`, `R<n>`, `r<n>`, `x<n>`) are strictly canonical and invariant
//! under vertex renumbering (BD-182.03): `R<n>` counts membership in Vismara relevant cycles
//! (the union of all minimum cycle bases), `r<n>` is the exact shortest simple cycle length
//! through the vertex, and `x<n>` counts incident non-bridge ring bonds.
//!
//! Stereochemistry: `@` and `@@` match ONLY when the target atom's `StereoState` is
//! `Specified` with matching tetrahedral parity; `UnspecifiedPossible` and `NotStereogenic`
//! never match (INV-RUNG-08).

use super::{
    AtomExpr, AtomPrimitive, BondExpr, BondPrimitive, ElementAromaticity, MatchSummary, QueryBond,
    QueryLigand, SmartsMatch, SmartsPattern,
};
use crate::aromaticity::kekulize;
use crate::graph::{BondOrder, Chirality, Ligand, MolGraph, TetrahedralSpec, Vertex};
use crate::id::SIZE_CAP_HEAVY_ATOMS;
use crate::perceive::Molecule;
use crate::rings::{RingInfo, heavy_adjacency, perceive_rings};
use crate::stereo::{StereoElement, StereoState, classify};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub(crate) fn match_smarts(molecule: &Molecule, pattern: &SmartsPattern) -> MatchSummary {
    let ctx = MatchContext::build(molecule, pattern.contains_chirality());
    let mut cache: BTreeMap<(usize, usize), bool> = BTreeMap::new();
    let mut raw_embeddings: Vec<Vec<usize>> = Vec::new();
    search_pattern(&ctx, pattern, None, false, &mut cache, &mut raw_embeddings);

    raw_embeddings.sort_unstable();
    raw_embeddings.dedup();

    let mut unique_sets: BTreeSet<Vec<usize>> = BTreeSet::new();
    let mut embeddings = Vec::with_capacity(raw_embeddings.len());
    for atoms in raw_embeddings {
        let mut sorted_set = atoms.clone();
        sorted_set.sort_unstable();
        unique_sets.insert(sorted_set);
        embeddings.push(SmartsMatch { atoms });
    }

    MatchSummary {
        embeddings,
        unique_atom_sets: unique_sets.into_iter().collect(),
    }
}

struct MatchContext<'a> {
    graph: &'a MolGraph,
    rings: RingInfo,
    is_aromatic_atom: Vec<bool>,
    ring_bond_count: Vec<u8>,
    smallest_ring_size: Vec<Option<u8>>,
    relevant_ring_count: Vec<u8>,
    total_valence: Vec<u8>,
    total_hydrogens: Vec<u8>,
    specified_tetrahedral: BTreeMap<usize, TetrahedralSpec>,
}

impl<'a> MatchContext<'a> {
    fn build(molecule: &'a Molecule, need_stereo: bool) -> Self {
        let graph = molecule.graph();
        let n = graph.vertex_count();
        let rings = perceive_rings(graph);

        let mut is_aromatic_atom = vec![false; n];
        let mut ring_bond_count = vec![0u8; n];
        for (bond_idx, bond) in graph.bonds().iter().enumerate() {
            if bond.order == BondOrder::Aromatic {
                is_aromatic_atom[bond.a] = true;
                is_aromatic_atom[bond.b] = true;
            }
            if rings.is_ring_bond(bond_idx) {
                ring_bond_count[bond.a] = ring_bond_count[bond.a].saturating_add(1);
                ring_bond_count[bond.b] = ring_bond_count[bond.b].saturating_add(1);
            }
        }

        let (smallest_ring_size, relevant_ring_count) = compute_canonical_ring_metrics(graph, &rings);

        // Total valence from Kekulé bond orders + counted hydrogens.
        let kekule = kekulize(graph).ok();
        let valence_graph = kekule.as_ref().unwrap_or(graph);
        let mut total_valence = vec![0u8; n];
        let mut total_hydrogens = vec![0u8; n];
        for v in 0..n {
            if let Vertex::Atom(atom) = graph.vertices()[v] {
                let mut h_total = u16::from(atom.hydrogens);
                for &(nbr, _) in graph.neighbors(v) {
                    if graph.vertices()[nbr]
                        .atom()
                        .is_some_and(|a| a.is_hydrogen())
                    {
                        h_total = h_total.saturating_add(1);
                    }
                }
                total_hydrogens[v] = u8::try_from(h_total).unwrap_or(u8::MAX);

                let mut val = u32::from(atom.hydrogens);
                for &(_, b_idx) in valence_graph.neighbors(v) {
                    val = val.saturating_add(
                        valence_graph.bonds()[b_idx]
                            .order
                            .kekule_valence()
                            .unwrap_or(1),
                    );
                }
                total_valence[v] = u8::try_from(val).unwrap_or(u8::MAX);
            }
        }

        let mut specified_tetrahedral = BTreeMap::new();
        if need_stereo && graph.heavy_atom_count() <= SIZE_CAP_HEAVY_ATOMS {
            let classified = classify(graph);
            let specified_centers: BTreeSet<usize> = classified
                .assignments
                .into_iter()
                .filter(|a| a.state == StereoState::Specified)
                .filter_map(|a| match a.element {
                    StereoElement::Tetrahedral { center } => Some(center),
                    StereoElement::DoubleBond { .. } => None,
                })
                .collect();
            for spec in graph.normalized_tetrahedral() {
                if specified_centers.contains(&spec.center) {
                    specified_tetrahedral.insert(spec.center, spec);
                }
            }
        }

        Self {
            graph,
            rings,
            is_aromatic_atom,
            ring_bond_count,
            smallest_ring_size,
            relevant_ring_count,
            total_valence,
            total_hydrogens,
            specified_tetrahedral,
        }
    }
}

/// Compute strictly permutation-invariant `smallest_ring_size` and Vismara relevant-cycle
/// membership counts for every vertex of `graph`.
fn compute_canonical_ring_metrics(graph: &MolGraph, rings: &RingInfo) -> (Vec<Option<u8>>, Vec<u8>) {
    let n = graph.vertex_count();
    let m = graph.bonds().len();
    let mut smallest = vec![None; n];
    let mut rel_count = vec![0u8; n];
    if rings.basis_size() == 0 {
        return (smallest, rel_count);
    }

    let adj = heavy_adjacency(graph);
    let mut candidate_cycles: BTreeSet<Vec<usize>> = BTreeSet::new();

    // Seed with the minimum cycle basis itself so no basis cycle can ever be missed.
    for ring in rings.basis() {
        let mut edges = ring.bonds.clone();
        edges.sort_unstable();
        candidate_cycles.insert(edges);
    }

    // For every ring bond e = (u, w), find shortest distance without e and enumerate all
    // shortest simple paths (up to symmetric cap) so tied MCB cycles (e.g. cubane faces,
    // adamantane 6-rings) are all included symmetrically regardless of vertex numbering.
    for (edge_idx, bond) in graph.bonds().iter().enumerate() {
        if !rings.is_ring_bond(edge_idx) {
            continue;
        }
        let u = bond.a;
        let w = bond.b;
        let dist_u = bfs_excluding_edge(&adj, u, edge_idx);
        let d = dist_u[w];
        if d == usize::MAX {
            continue;
        }
        let cycle_len = d + 1;
        let len_u8 = u8::try_from(cycle_len).unwrap_or(u8::MAX);
        for v in [u, w] {
            smallest[v] = Some(smallest[v].map_or(len_u8, |cur| cur.min(len_u8)));
        }

        let dist_w = bfs_excluding_edge(&adj, w, edge_idx);
        // Count shortest paths u -> w via DP on the shortest-path DAG.
        let mut by_layer: Vec<Vec<usize>> = vec![Vec::new(); d + 1];
        for v in 0..n {
            if dist_u[v] <= d && dist_w[v] <= d && dist_u[v] + dist_w[v] == d {
                by_layer[dist_u[v]].push(v);
            }
        }
        let mut ways = vec![0usize; n];
        ways[u] = 1;
        for (layer, nodes) in by_layer.iter().enumerate().take(d) {
            for &x in nodes {
                let wx = ways[x];
                if wx == 0 {
                    continue;
                }
                for &(y, b) in &adj[x] {
                    if b != edge_idx && dist_u[y] == layer + 1 && dist_u[y] + dist_w[y] == d {
                        ways[y] = ways[y].saturating_add(wx);
                    }
                }
            }
        }

        if ways[w] <= 128 {
            let mut path_edges = Vec::with_capacity(cycle_len);
            path_edges.push(edge_idx);
            let mut path_verts = Vec::with_capacity(cycle_len);
            path_verts.push(u);
            let mut collector = ShortestPathCollector {
                adj: &adj,
                target: w,
                skip_edge: edge_idx,
                d,
                dist_u: &dist_u,
                dist_w: &dist_w,
                path_edges,
                path_verts,
                smallest: &mut smallest,
                out: &mut candidate_cycles,
            };
            collector.dfs(u);
        }
    }

    // Also run per-vertex shortest cycle update for any ring atom whose smallest cycle wasn't
    // already updated (guaranteed covered by its incident ring bonds above, since every ring
    // atom has at least two incident ring bonds).
    // Filter candidates by Vismara relevance: a cycle C of length L is relevant iff it is NOT
    // in the GF(2) span of strictly shorter cycles (< L).
    let mut by_len: BTreeMap<usize, Vec<Vec<usize>>> = BTreeMap::new();
    for edges in candidate_cycles {
        by_len.entry(edges.len()).or_default().push(edges);
    }

    let words = m.div_ceil(64);
    let mut basis_pivots: Vec<(usize, Vec<u64>)> = Vec::new();
    let mut relevant_cycles: Vec<Vec<usize>> = Vec::new();

    for (_len, group) in by_len {
        let mut group_vecs: Vec<(Vec<usize>, Vec<u64>)> = Vec::with_capacity(group.len());
        // First pass: test EVERY cycle of length L against ONLY strictly shorter cycles (< L)!
        for edges in group {
            let mut bits = vec![0u64; words];
            for &e in &edges {
                bits[e / 64] |= 1u64 << (e % 64);
            }
            let mut reduced = bits.clone();
            reduce_gf2(&mut reduced, &basis_pivots);
            if reduced.iter().any(|&w| w != 0) {
                relevant_cycles.push(edges.clone());
                group_vecs.push((edges, bits));
            }
        }
        // Second pass: insert the length-L relevant cycles into the GF(2) span for lengths > L.
        for (_, mut bits) in group_vecs {
            reduce_gf2(&mut bits, &basis_pivots);
            if let Some(pivot) = first_set_bit(&bits) {
                basis_pivots.push((pivot, bits));
            }
        }
    }

    // Count distinct relevant cycles containing each vertex.
    let mut seen_vert = vec![false; n];
    for edges in &relevant_cycles {
        let mut verts = Vec::with_capacity(edges.len());
        for &e in edges {
            let b = graph.bonds()[e];
            for v in [b.a, b.b] {
                if !seen_vert[v] {
                    seen_vert[v] = true;
                    verts.push(v);
                }
            }
        }
        let len_u8 = u8::try_from(edges.len()).unwrap_or(u8::MAX);
        for v in verts {
            seen_vert[v] = false;
            rel_count[v] = rel_count[v].saturating_add(1);
            smallest[v] = Some(smallest[v].map_or(len_u8, |cur| cur.min(len_u8)));
        }
    }

    (smallest, rel_count)
}

fn bfs_excluding_edge(adj: &[Vec<(usize, usize)>], start: usize, skip_edge: usize) -> Vec<usize> {
    let mut dist = vec![usize::MAX; adj.len()];
    let mut queue = VecDeque::new();
    dist[start] = 0;
    queue.push_back(start);
    while let Some(v) = queue.pop_front() {
        let next_d = dist[v] + 1;
        for &(w, b) in &adj[v] {
            if b != skip_edge && dist[w] == usize::MAX {
                dist[w] = next_d;
                queue.push_back(w);
            }
        }
    }
    dist
}

struct ShortestPathCollector<'a> {
    adj: &'a [Vec<(usize, usize)>],
    target: usize,
    skip_edge: usize,
    d: usize,
    dist_u: &'a [usize],
    dist_w: &'a [usize],
    path_edges: Vec<usize>,
    path_verts: Vec<usize>,
    smallest: &'a mut [Option<u8>],
    out: &'a mut BTreeSet<Vec<usize>>,
}

impl ShortestPathCollector<'_> {
    fn dfs(&mut self, cur: usize) {
        if cur == self.target {
            let mut sorted = self.path_edges.clone();
            sorted.sort_unstable();
            let len_u8 = u8::try_from(sorted.len()).unwrap_or(u8::MAX);
            for &v in &self.path_verts {
                self.smallest[v] = Some(self.smallest[v].map_or(len_u8, |c| c.min(len_u8)));
            }
            self.out.insert(sorted);
            return;
        }
        let next_layer = self.dist_u[cur] + 1;
        for &(nbr, b) in &self.adj[cur] {
            if b != self.skip_edge
                && self.dist_u[nbr] == next_layer
                && self.dist_u[nbr] + self.dist_w[nbr] == self.d
            {
                self.path_edges.push(b);
                self.path_verts.push(nbr);
                self.dfs(nbr);
                self.path_verts.pop();
                self.path_edges.pop();
            }
        }
    }
}

fn reduce_gf2(bits: &mut [u64], basis: &[(usize, Vec<u64>)]) {
    for (pivot, row) in basis {
        if (bits[*pivot / 64] >> (*pivot % 64)) & 1 != 0 {
            for (a, b) in bits.iter_mut().zip(row.iter()) {
                *a ^= *b;
            }
        }
    }
}

fn first_set_bit(bits: &[u64]) -> Option<usize> {
    for (word_idx, &w) in bits.iter().enumerate() {
        if w != 0 {
            return Some(word_idx * 64 + w.trailing_zeros() as usize);
        }
    }
    None
}

// ---- Query graph backtracking isomorphism ----

fn search_pattern(
    ctx: &MatchContext<'_>,
    pattern: &SmartsPattern,
    anchor_atom0: Option<usize>,
    stop_after_first: bool,
    cache: &mut BTreeMap<(usize, usize), bool>,
    out: &mut Vec<Vec<usize>>,
) {
    let qn = pattern.atom_count();
    let tn = ctx.graph.vertex_count();
    if qn == 0 || qn > tn {
        return;
    }

    // Build query adjacency list.
    let mut q_adj: Vec<Vec<(usize, &QueryBond)>> = vec![Vec::new(); qn];
    for bond in pattern.bonds() {
        q_adj[bond.a].push((bond.b, bond));
        q_adj[bond.b].push((bond.a, bond));
    }

    // Determine deterministic connected search order starting from query atom 0 (preserving
    // anchor_atom0 at step 0!).
    let mut order = Vec::with_capacity(qn);
    let mut visited = vec![false; qn];
    for start in 0..qn {
        if visited[start] {
            continue;
        }
        let mut queue = VecDeque::new();
        visited[start] = true;
        queue.push_back(start);
        while let Some(u) = queue.pop_front() {
            order.push(u);
            for &(v, _) in &q_adj[u] {
                if !visited[v] {
                    visited[v] = true;
                    queue.push_back(v);
                }
            }
        }
    }

    // For each step `step` in `order`, collect back-edges to already-placed query atoms.
    let mut rank_of = vec![0usize; qn];
    for (step, &q) in order.iter().enumerate() {
        rank_of[q] = step;
    }
    let mut back_edges: Vec<Vec<(usize, &QueryBond)>> = vec![Vec::new(); qn];
    for (step, &q) in order.iter().enumerate() {
        for &(nbr, bond) in &q_adj[q] {
            if rank_of[nbr] < step {
                back_edges[step].push((nbr, bond));
            }
        }
    }

    // Precompute per-query-atom candidate target vertices via sound 3-valued pre-filtering
    // (exact for non-chiral atoms, sound under arbitrary `!` negation of `@`/`@@`).
    let mut candidates: Vec<Vec<usize>> = Vec::with_capacity(qn);
    for q in 0..qn {
        let mut cands = Vec::new();
        if q == 0
            && let Some(target_v) = anchor_atom0
        {
            if eval_atom_expr_prefilter(ctx, &pattern.atoms()[0].expr, target_v, cache)
                != Some(false)
            {
                cands.push(target_v);
            }
        } else {
            for v in 0..tn {
                if eval_atom_expr_prefilter(ctx, &pattern.atoms()[q].expr, v, cache) != Some(false)
                {
                    cands.push(v);
                }
            }
        }
        if cands.is_empty() {
            return;
        }
        candidates.push(cands);
    }

    let chiral_atoms: Vec<usize> = (0..qn)
        .filter(|&q| pattern.atoms()[q].expr.contains_chirality())
        .collect();

    let mut runner = BacktrackRunner {
        ctx,
        pattern,
        order: &order,
        back_edges: &back_edges,
        candidates: &candidates,
        chiral_atoms: &chiral_atoms,
        mapping: vec![usize::MAX; qn],
        used: vec![false; tn],
        stop_after_first,
        found_any: false,
        cache,
        out,
    };
    runner.step(0);
}

struct BacktrackRunner<'a, 'b> {
    ctx: &'a MatchContext<'a>,
    pattern: &'a SmartsPattern,
    order: &'a [usize],
    back_edges: &'a [Vec<(usize, &'a QueryBond)>],
    candidates: &'a [Vec<usize>],
    chiral_atoms: &'a [usize],
    mapping: Vec<usize>,
    used: Vec<bool>,
    stop_after_first: bool,
    found_any: bool,
    cache: &'b mut BTreeMap<(usize, usize), bool>,
    out: &'b mut Vec<Vec<usize>>,
}

impl BacktrackRunner<'_, '_> {
    fn step(&mut self, step: usize) {
        if self.stop_after_first && self.found_any {
            return;
        }
        if step == self.order.len() {
            for &q in self.chiral_atoms {
                if !eval_atom_expr_with_mapping(
                    self.ctx,
                    self.pattern,
                    q,
                    &self.pattern.atoms()[q].expr,
                    &self.mapping,
                    self.cache,
                ) {
                    return;
                }
            }
            self.found_any = true;
            self.out.push(self.mapping.clone());
            return;
        }

        let q = self.order[step];
        let back = &self.back_edges[step];

        if let Some(&(anchor_q, first_bond)) = back.first() {
            let anchor_v = self.mapping[anchor_q];
            for &(cand_v, target_bond_idx) in self.ctx.graph.neighbors(anchor_v) {
                if self.used[cand_v] {
                    continue;
                }
                if self.candidates[q].binary_search(&cand_v).is_err() {
                    continue;
                }
                if !eval_bond_expr(self.ctx, &first_bond.expr, target_bond_idx) {
                    continue;
                }
                let mut all_ok = true;
                for &(other_q, q_bond) in &back[1..] {
                    let other_v = self.mapping[other_q];
                    let Some(b_idx) = self.ctx.graph.bond_index(cand_v, other_v) else {
                        all_ok = false;
                        break;
                    };
                    if !eval_bond_expr(self.ctx, &q_bond.expr, b_idx) {
                        all_ok = false;
                        break;
                    }
                }
                if !all_ok {
                    continue;
                }
                self.mapping[q] = cand_v;
                self.used[cand_v] = true;
                self.step(step + 1);
                self.used[cand_v] = false;
                self.mapping[q] = usize::MAX;
                if self.stop_after_first && self.found_any {
                    return;
                }
            }
        } else {
            for &cand_v in &self.candidates[q] {
                if self.used[cand_v] {
                    continue;
                }
                self.mapping[q] = cand_v;
                self.used[cand_v] = true;
                self.step(step + 1);
                self.used[cand_v] = false;
                self.mapping[q] = usize::MAX;
                if self.stop_after_first && self.found_any {
                    return;
                }
            }
        }
    }
}

// ---- Atom & Bond expression evaluation ----

/// Three-valued sound pre-filter (`Some(true)` / `Some(false)` / `None` = deferred parity).
fn eval_atom_expr_prefilter(
    ctx: &MatchContext<'_>,
    expr: &AtomExpr,
    v: usize,
    cache: &mut BTreeMap<(usize, usize), bool>,
) -> Option<bool> {
    match expr {
        AtomExpr::Prim(AtomPrimitive::Chirality(_)) => {
            if ctx.specified_tetrahedral.contains_key(&v) {
                None
            } else {
                Some(false)
            }
        }
        AtomExpr::Prim(p) => Some(eval_atom_prim(ctx, p, v, cache)),
        AtomExpr::Not(inner) => eval_atom_expr_prefilter(ctx, inner, v, cache).map(|b| !b),
        AtomExpr::AndHigh(items) | AtomExpr::AndLow(items) => {
            let mut unknown = false;
            for e in items {
                match eval_atom_expr_prefilter(ctx, e, v, cache) {
                    Some(false) => return Some(false),
                    None => unknown = true,
                    Some(true) => {}
                }
            }
            if unknown { None } else { Some(true) }
        }
        AtomExpr::Or(items) => {
            let mut unknown = false;
            for e in items {
                match eval_atom_expr_prefilter(ctx, e, v, cache) {
                    Some(true) => return Some(true),
                    None => unknown = true,
                    Some(false) => {}
                }
            }
            if unknown { None } else { Some(false) }
        }
    }
}

fn eval_atom_prim(
    ctx: &MatchContext<'_>,
    prim: &AtomPrimitive,
    v: usize,
    cache: &mut BTreeMap<(usize, usize), bool>,
) -> bool {
    let vertex = ctx.graph.vertices()[v];
    match prim {
        AtomPrimitive::Wildcard => matches!(vertex, Vertex::Atom(_)),
        AtomPrimitive::AnyAliphatic => {
            matches!(vertex, Vertex::Atom(_)) && !ctx.is_aromatic_atom[v]
        }
        AtomPrimitive::AnyAromatic => matches!(vertex, Vertex::Atom(_)) && ctx.is_aromatic_atom[v],
        AtomPrimitive::Element {
            atomic_number: 0,
            aromaticity: ElementAromaticity::Any,
        } => matches!(vertex, Vertex::AttachmentSite),
        AtomPrimitive::Element {
            atomic_number,
            aromaticity,
        } => {
            let Vertex::Atom(atom) = vertex else {
                return false;
            };
            if atom.atomic_number() != *atomic_number {
                return false;
            }
            match aromaticity {
                ElementAromaticity::Any => true,
                ElementAromaticity::Aliphatic => !ctx.is_aromatic_atom[v],
                ElementAromaticity::Aromatic => ctx.is_aromatic_atom[v],
            }
        }
        AtomPrimitive::TotalHydrogens(n) => {
            matches!(vertex, Vertex::Atom(_)) && ctx.total_hydrogens[v] == *n
        }
        AtomPrimitive::ImplicitHydrogens(n) => {
            let Vertex::Atom(atom) = vertex else {
                return false;
            };
            match n {
                None => atom.hydrogens >= 1,
                Some(k) => atom.hydrogens == *k,
            }
        }
        AtomPrimitive::Degree(n) => ctx.graph.degree(v) == usize::from(*n),
        AtomPrimitive::Connectivity(n) => {
            let Vertex::Atom(atom) = vertex else {
                return ctx.graph.degree(v) == usize::from(*n);
            };
            ctx.graph.degree(v) + usize::from(atom.hydrogens) == usize::from(*n)
        }
        AtomPrimitive::Valence(n) => {
            matches!(vertex, Vertex::Atom(_)) && ctx.total_valence[v] == *n
        }
        AtomPrimitive::Charge(q) => {
            let Vertex::Atom(atom) = vertex else {
                return false;
            };
            atom.charge == *q
        }
        AtomPrimitive::Isotope(mass) => {
            let Vertex::Atom(atom) = vertex else {
                return false;
            };
            atom.isotope() == Some(*mass)
        }
        AtomPrimitive::RingMembership(n) => match n {
            None => ctx.rings.is_ring_atom(v),
            Some(0) => !ctx.rings.is_ring_atom(v),
            Some(k) => ctx.relevant_ring_count[v] == *k,
        },
        AtomPrimitive::SmallestRingSize(n) => match n {
            None => ctx.rings.is_ring_atom(v),
            Some(k) => ctx.smallest_ring_size[v] == Some(*k),
        },
        AtomPrimitive::RingBondCount(n) => match n {
            None => ctx.ring_bond_count[v] >= 1,
            Some(k) => ctx.ring_bond_count[v] == *k,
        },
        // Handled by `eval_atom_expr_prefilter` (3-valued) and `eval_atom_expr_with_mapping`
        // (full tetrahedral parity); fail closed if ever called directly without a mapping.
        AtomPrimitive::Chirality(_) => false,
        AtomPrimitive::Recursive(inner) => {
            let key = (std::ptr::from_ref(inner.as_ref()) as usize, v);
            if let Some(&cached) = cache.get(&key) {
                return cached;
            }
            let mut witness = Vec::new();
            search_pattern(ctx, inner, Some(v), true, cache, &mut witness);
            let matched = !witness.is_empty();
            cache.insert(key, matched);
            matched
        }
    }
}

/// Full post-mapping atom evaluation including exact tetrahedral `@`/`@@` parity checks
/// (handles arbitrary boolean nesting such as `[!@]` or `[C;@,N]`).
fn eval_atom_expr_with_mapping(
    ctx: &MatchContext<'_>,
    pattern: &SmartsPattern,
    q: usize,
    expr: &AtomExpr,
    mapping: &[usize],
    cache: &mut BTreeMap<(usize, usize), bool>,
) -> bool {
    let v = mapping[q];
    match expr {
        AtomExpr::Prim(AtomPrimitive::Chirality(query_ch)) => {
            check_tetrahedral_chirality(ctx, pattern, q, v, *query_ch, mapping)
        }
        AtomExpr::Prim(p) => eval_atom_prim(ctx, p, v, cache),
        AtomExpr::Not(inner) => {
            !eval_atom_expr_with_mapping(ctx, pattern, q, inner, mapping, cache)
        }
        AtomExpr::AndHigh(items) | AtomExpr::AndLow(items) => items
            .iter()
            .all(|e| eval_atom_expr_with_mapping(ctx, pattern, q, e, mapping, cache)),
        AtomExpr::Or(items) => items
            .iter()
            .any(|e| eval_atom_expr_with_mapping(ctx, pattern, q, e, mapping, cache)),
    }
}

fn check_tetrahedral_chirality(
    ctx: &MatchContext<'_>,
    pattern: &SmartsPattern,
    q: usize,
    v: usize,
    query_ch: Chirality,
    mapping: &[usize],
) -> bool {
    // INV-RUNG-08: UnspecifiedPossible and NotStereogenic NEVER match `@` or `@@`.
    let Some(spec) = ctx.specified_tetrahedral.get(&v) else {
        return false;
    };
    let atom_info = &pattern.atoms()[q];
    let mut q_ligands: Vec<Ligand> = Vec::with_capacity(4);
    for &slot in &atom_info.stereo_slots {
        match slot {
            QueryLigand::Atom(q_nbr) => q_ligands.push(Ligand::Vertex(mapping[q_nbr])),
            QueryLigand::ImplicitHydrogen => q_ligands.push(Ligand::ImplicitHydrogen),
        }
    }
    if q_ligands.len() == 3
        && !q_ligands.contains(&Ligand::ImplicitHydrogen)
        && spec.ligands.contains(&Ligand::ImplicitHydrogen)
    {
        let insert_at = if atom_info.tree_parent.is_some() { 1 } else { 0 };
        q_ligands.insert(insert_at, Ligand::ImplicitHydrogen);
    }
    if q_ligands.len() != 4 {
        return false;
    }
    let mut perm = [0usize; 4];
    for (i, lig) in q_ligands.iter().enumerate() {
        let Some(pos) = spec.ligands.iter().position(|l| l == lig) else {
            return false;
        };
        perm[i] = pos;
    }
    // Check bijection & compute inversion parity.
    let mut inversions = 0usize;
    for i in 0..4 {
        for j in (i + 1)..4 {
            if perm[i] == perm[j] {
                return false;
            }
            if perm[i] > perm[j] {
                inversions += 1;
            }
        }
    }
    let odd = inversions % 2 == 1;
    spec.chirality.flipped_if(odd) == query_ch
}

fn eval_bond_expr(ctx: &MatchContext<'_>, expr: &BondExpr, bond_idx: usize) -> bool {
    let bond = ctx.graph.bonds()[bond_idx];
    match expr {
        BondExpr::Implicit => matches!(bond.order, BondOrder::Single | BondOrder::Aromatic),
        BondExpr::Prim(p) => match p {
            BondPrimitive::Single => bond.order == BondOrder::Single,
            BondPrimitive::Double => bond.order == BondOrder::Double,
            BondPrimitive::Triple => bond.order == BondOrder::Triple,
            BondPrimitive::Quadruple => bond.order == BondOrder::Quadruple,
            BondPrimitive::Aromatic => bond.order == BondOrder::Aromatic,
            BondPrimitive::Any => true,
            BondPrimitive::Ring => ctx.rings.is_ring_bond(bond_idx),
        },
        BondExpr::Not(inner) => !eval_bond_expr(ctx, inner, bond_idx),
        BondExpr::AndHigh(items) | BondExpr::AndLow(items) => {
            items.iter().all(|e| eval_bond_expr(ctx, e, bond_idx))
        }
        BondExpr::Or(items) => items.iter().any(|e| eval_bond_expr(ctx, e, bond_idx)),
    }
}

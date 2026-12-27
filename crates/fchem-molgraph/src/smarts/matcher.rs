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
    SmartsMatch, SmartsPattern,
};
use crate::graph::{BondOrder, Chirality, Ligand, MolGraph, TetrahedralSpec, Vertex};
use crate::id::check_size_cap;
use crate::perceive::Molecule;
use crate::refusal::Refusal;
use crate::rings::{RingInfo, perceive_rings};
use crate::stereo::{StereoElement, StereoState, classify};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub(crate) fn match_smarts(
    molecule: &Molecule,
    pattern: &SmartsPattern,
) -> Result<MatchSummary, Refusal> {
    let need_stereo = pattern.contains_chirality();
    if need_stereo {
        // Treating skipped classification as false would also turn a negated
        // predicate into a false positive, including inside recursive SMARTS.
        check_size_cap(molecule.graph())?;
    }
    let ctx = MatchContext::build(molecule, need_stereo)?;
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

    Ok(MatchSummary {
        embeddings,
        unique_atom_sets: unique_sets.into_iter().collect(),
    })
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
    fn build(molecule: &'a Molecule, need_stereo: bool) -> Result<Self, Refusal> {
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
        let valence_graph = molecule.kekule_graph()?;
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
                            .ok_or_else(|| {
                                Refusal::valence(Some(v), "unresolved aromatic bond order")
                            })?,
                    );
                }
                total_valence[v] = u8::try_from(val).unwrap_or(u8::MAX);
            }
        }

        let mut specified_tetrahedral = BTreeMap::new();
        if need_stereo {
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

        Ok(Self {
            graph,
            rings,
            is_aromatic_atom,
            ring_bond_count,
            smallest_ring_size,
            relevant_ring_count,
            total_valence,
            total_hydrogens,
            specified_tetrahedral,
        })
    }
}

/// Compute strictly permutation-invariant `smallest_ring_size` and Vismara (1997)
/// relevant-cycle membership counts for every vertex of `graph`.
///
/// By Vismara's Theorem 2, every relevant cycle of length `L` passing through a ring vertex
/// `r` belongs to a unique prototype family anchored at `r`:
/// - Odd (`L = 2d + 1`): a ring edge `(u, w)` with `dist_r[u] == dist_r[w] == d`;
/// - Even (`L = 2d`, `d >= 2`): an antipodal vertex `x` with `dist_r[x] == d` and an
///   unordered pair of distinct shortest-path predecessors `{p, q}` of `x`.
///
/// All shortest-path pairs in one family lie in the same coset modulo `span_GF2(cycles < L)`,
/// so a single representative per family decides relevance of the entire family; when
/// relevant, every shortest-path pair in that family is provably internally disjoint and
/// contributes a distinct simple relevant cycle through `r`, giving exact count
/// `ways_r[u] * ways_r[w]` (odd) or `ways_r[p] * ways_r[q]` (even) with zero dependence on
/// input vertex order, MCB tie-breaking, or path-enumeration caps.
fn compute_canonical_ring_metrics(graph: &MolGraph, rings: &RingInfo) -> (Vec<Option<u8>>, Vec<u8>) {
    let n = graph.vertex_count();
    let m = graph.bonds().len();
    let mut smallest = vec![None; n];
    let mut rel_count = vec![0u8; n];
    let target_rank = rings.basis_size();
    if target_rank == 0 {
        return (smallest, rel_count);
    }

    // Build ring-only adjacency directly from non-bridge ring bonds (a bridge edge cannot lie
    // on any simple cycle or shorten any path within a 2-edge-connected component).
    let mut ring_adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
    let mut ring_edges: Vec<(usize, usize, usize)> = Vec::new();
    for (edge_idx, bond) in graph.bonds().iter().enumerate() {
        if rings.is_ring_bond(edge_idx) {
            ring_edges.push((bond.a, bond.b, edge_idx));
            ring_adj[bond.a].push((bond.b, edge_idx));
            ring_adj[bond.b].push((bond.a, edge_idx));
        }
    }

    struct RootDag {
        root: usize,
        rep_parent: Vec<Option<(usize, usize)>>,
    }

    enum FamilyKind {
        Odd { u: usize, w: usize, edge_idx: usize },
        Even { p: usize, e_p: usize, q: usize, e_q: usize },
    }

    struct CandidateFamily {
        dag_idx: usize,
        kind: FamilyKind,
        multiplicity: u64,
    }

    let mut dags: Vec<RootDag> = Vec::new();
    let mut by_len: BTreeMap<usize, Vec<CandidateFamily>> = BTreeMap::new();

    for root in 0..n {
        if !rings.is_ring_atom(root) {
            continue;
        }
        let deg_r = ring_adj[root].len();
        let use_mask = deg_r <= 64;

        let mut dist = vec![usize::MAX; n];
        let mut ways = vec![0u64; n];
        let mut first_step_mask = vec![0u64; n];
        let mut preds: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
        let mut rep_parent: Vec<Option<(usize, usize)>> = vec![None; n];
        let mut queue = VecDeque::new();

        dist[root] = 0;
        ways[root] = 1;
        queue.push_back(root);

        while let Some(v) = queue.pop_front() {
            let next_d = dist[v] + 1;
            for (nbr_slot, &(w, b)) in ring_adj[v].iter().enumerate() {
                if dist[w] == usize::MAX {
                    dist[w] = next_d;
                    rep_parent[w] = Some((v, b));
                    preds[w].push((v, b));
                    ways[w] = ways[v];
                    if use_mask {
                        first_step_mask[w] = if v == root {
                            1u64 << nbr_slot
                        } else {
                            first_step_mask[v]
                        };
                    }
                    queue.push_back(w);
                } else if dist[w] == next_d {
                    preds[w].push((v, b));
                    ways[w] = ways[w].saturating_add(ways[v]);
                    if use_mask {
                        first_step_mask[w] |= if v == root {
                            1u64 << nbr_slot
                        } else {
                            first_step_mask[v]
                        };
                    }
                }
            }
        }

        let dag_idx = dags.len();
        dags.push(RootDag { root, rep_parent });

        // Odd prototype families: ring edge `(u, w)` with `dist[u] == dist[w] >= 1` (`L = 2d + 1`).
        for &(u, w, edge_idx) in &ring_edges {
            let du = dist[u];
            if du != usize::MAX && du >= 1 && du == dist[w] {
                if use_mask && (first_step_mask[u] & first_step_mask[w]) != 0 {
                    continue;
                }
                let len = 2 * du + 1;
                let multiplicity = ways[u].saturating_mul(ways[w]);
                by_len.entry(len).or_default().push(CandidateFamily {
                    dag_idx,
                    kind: FamilyKind::Odd { u, w, edge_idx },
                    multiplicity,
                });
            }
        }

        // Even prototype families: antipodal `x` (`dist[x] >= 2`) with unordered pred pairs `{p, q}`.
        for x in 0..n {
            let dx = dist[x];
            if dx == usize::MAX || dx < 2 || preds[x].len() < 2 {
                continue;
            }
            let len = 2 * dx;
            let px = &preds[x];
            for i in 0..px.len() {
                let (p, e_p) = px[i];
                for &(q, e_q) in &px[(i + 1)..] {
                    if use_mask && (first_step_mask[p] & first_step_mask[q]) != 0 {
                        continue;
                    }
                    let multiplicity = ways[p].saturating_mul(ways[q]);
                    by_len.entry(len).or_default().push(CandidateFamily {
                        dag_idx,
                        kind: FamilyKind::Even { p, e_p, q, e_q },
                        multiplicity,
                    });
                }
            }
        }
    }

    let words = m.div_ceil(64);
    let mut basis_pivots: Vec<(usize, Vec<u64>)> = Vec::with_capacity(target_rank);

    let xor_path_to_root = |bits: &mut [u64], dag: &RootDag, mut cur: usize| {
        while cur != dag.root {
            let (prev, edge_idx) = dag.rep_parent[cur]
                .expect("reachable ring vertex has shortest-path predecessor");
            bits[edge_idx / 64] ^= 1u64 << (edge_idx % 64);
            cur = prev;
        }
    };

    for (len, families) in by_len {
        let len_u8 = u8::try_from(len).unwrap_or(u8::MAX);
        let mut relevant_vecs: Vec<Vec<u64>> = Vec::new();

        // Pass 1: test EVERY length-`len` family against ONLY strictly shorter cycles (`< len`).
        for fam in &families {
            let dag = &dags[fam.dag_idx];
            let mut bits = vec![0u64; words];
            match fam.kind {
                FamilyKind::Odd { u, w, edge_idx } => {
                    bits[edge_idx / 64] ^= 1u64 << (edge_idx % 64);
                    xor_path_to_root(&mut bits, dag, u);
                    xor_path_to_root(&mut bits, dag, w);
                }
                FamilyKind::Even { p, e_p, q, e_q } => {
                    bits[e_p / 64] ^= 1u64 << (e_p % 64);
                    bits[e_q / 64] ^= 1u64 << (e_q % 64);
                    xor_path_to_root(&mut bits, dag, p);
                    xor_path_to_root(&mut bits, dag, q);
                }
            }
            let mut reduced = bits.clone();
            reduce_gf2(&mut reduced, &basis_pivots);
            if reduced.iter().any(|&w| w != 0) {
                let r = dag.root;
                let add = u8::try_from(fam.multiplicity.min(u64::from(u8::MAX))).unwrap_or(u8::MAX);
                rel_count[r] = rel_count[r].saturating_add(add);
                smallest[r] = Some(smallest[r].map_or(len_u8, |cur| cur.min(len_u8)));
                relevant_vecs.push(bits);
            }
        }

        // Pass 2: insert length-`len` relevant cycle vectors into the GF(2) span for lengths `> len`.
        for mut bits in relevant_vecs {
            reduce_gf2(&mut bits, &basis_pivots);
            if let Some(pivot) = first_set_bit(&bits) {
                basis_pivots.push((pivot, bits));
            }
        }

        if basis_pivots.len() >= target_rank {
            break;
        }
    }

    (smallest, rel_count)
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
    let mut q_ligands: Vec<Ligand> = atom_info
        .stereo_slots
        .iter()
        .map(|&q_nbr| Ligand::Vertex(mapping[q_nbr]))
        .collect();
    // When a tetrahedral query specifies 3 explicit neighbors, a single unmapped hydrogen
    // ligand on the target (either folded `ImplicitHydrogen` or an explicit isotope H such
    // as `[2H]`/`[3H]` retained by `H_CONVENTION`) fills the bracket-H slot (index 1 after
    // `tree_parent`, or index 0 for a component root). Queries that already name all 4
    // explicit neighbors use those 4 slots directly even if the bracket also mentions `H1`/`h1`.
    if q_ligands.len() == 3 {
        let mut missing = spec
            .ligands
            .iter()
            .copied()
            .filter(|l| !q_ligands.contains(l));
        let fourth = match (missing.next(), missing.next()) {
            (Some(lig), None) => lig,
            _ => return false,
        };
        let is_hydrogen_ligand = match fourth {
            Ligand::ImplicitHydrogen => true,
            Ligand::Vertex(u) => ctx.graph.vertices()[u]
                .atom()
                .is_some_and(|a| a.is_hydrogen()),
        };
        if !is_hydrogen_ligand {
            return false;
        }
        let insert_at = if atom_info.tree_parent.is_some() {
            1
        } else {
            0
        };
        q_ligands.insert(insert_at, fourth);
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

//! Canonical labelling by individualization and refinement (BD-036.05).
//!
//! The canonical form is the least leaf certificate over the whole search tree. The
//! certificate is a complete description of the graph relabelled by the leaf: vertex
//! attributes, bonds with orders, and the stereo descriptors expressed relative to the
//! leaf order. The initial cells are vertex attributes plus each vertex's distance profile
//! (an isomorphism invariant, see `initial_classes`), so cells stay unions of orbits while
//! vertices that colour refinement alone ties across orbits, such as those of three- and
//! six-membered rings in separate components, start apart; otherwise the search would visit
//! every interleaving of the two (C(16, 8) leaf classes for eight of each). Refinement and
//! target-cell choice depend only on graph structure, never on input order, so the tree of an isomorphic input is the image of this one and the least
//! certificate is the same (CG3-01). Equal certificates mean isomorphic graphs because the
//! certificate is the whole graph (CG3-02). Ties left by refinement are explored, never
//! broken by input order (PD-27). Subtrees are skipped only when a discovered automorphism
//! (two leaves with equal certificates, stereo included) maps an explored sibling onto them,
//! and only automorphisms that fix the current prefix pointwise are used.

use crate::graph::{Chirality, DoubleBondConfig, Ligand, sort_parity_is_odd};
use std::cell::Cell;
use std::collections::VecDeque;

thread_local! {
    static ENTRIES: Cell<u64> = const { Cell::new(0) };
}

/// Number of canonicalization runs started on this thread. Test instrumentation for the
/// size-cap check ("the hash routine was never entered"); it carries no identity meaning.
#[doc(hidden)]
pub fn canonicalization_entries() -> u64 {
    ENTRIES.with(Cell::get)
}

/// Bond-code weights for neighbour counting; 25 bits per order, so no carry below 2^25
/// neighbours in one cell.
const WEIGHT: [u128; 6] = [0, 1, 1 << 25, 1 << 50, 1 << 75, 1 << 100];
const MAX_STORED_AUTOMORPHISMS: usize = 256;

/// The graph as canonicalization sees it.
pub(crate) struct ColoredGraph {
    pub(crate) n: usize,
    /// kind, Z, isotope (u16 LE), charge, hydrogens.
    pub(crate) attrs: Vec<[u8; 6]>,
    pub(crate) adj: Vec<Vec<(u32, u8)>>,
    pub(crate) bonds: Vec<(u32, u32, u8)>,
    /// Initial cell rank per vertex (`initial_classes` with the distance profile).
    pub(crate) class: Vec<u32>,
}

impl ColoredGraph {
    pub(crate) fn new(
        attrs: Vec<[u8; 6]>,
        adj: Vec<Vec<(u32, u8)>>,
        bonds: Vec<(u32, u32, u8)>,
    ) -> Self {
        let class = initial_classes(&attrs, &adj, true);
        Self {
            n: attrs.len(),
            attrs,
            adj,
            bonds,
            class,
        }
    }
}

/// Dense rank of each vertex's attributes and, with `profile`, its distance profile: the
/// number of vertices unreachable from it, then the number at each BFS distance 1, 2, ...
/// Both are isomorphism invariants, so equal ranks never separate an orbit and the canonical
/// form stays independent of input order; the profile only starts apart vertices that colour
/// refinement would leave tied. O(n (n + m)), once per graph.
fn initial_classes(attrs: &[[u8; 6]], adj: &[Vec<(u32, u8)>], profile: bool) -> Vec<u32> {
    let n = attrs.len();
    let mut dist = vec![u32::MAX; n];
    let mut queue = VecDeque::new();
    let keys: Vec<([u8; 6], Vec<u32>)> = (0..n)
        .map(|v| {
            let mut counts = vec![0u32];
            if profile {
                dist.fill(u32::MAX);
                dist[v] = 0;
                queue.push_back(v);
                let mut reached = 1usize;
                while let Some(x) = queue.pop_front() {
                    for &(y, _) in &adj[x] {
                        let y = y as usize;
                        if dist[y] == u32::MAX {
                            dist[y] = dist[x] + 1;
                            let d = dist[y] as usize;
                            if counts.len() <= d {
                                counts.resize(d + 1, 0);
                            }
                            counts[d] += 1;
                            reached += 1;
                            queue.push_back(y);
                        }
                    }
                }
                counts[0] = (n - reached) as u32;
            }
            (attrs[v], counts)
        })
        .collect();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| keys[a].cmp(&keys[b]));
    let mut class = vec![0u32; n];
    let mut rank = 0u32;
    for (i, &v) in order.iter().enumerate() {
        if i > 0 && keys[v] != keys[order[i - 1]] {
            rank += 1;
        }
        class[v] = rank;
    }
    class
}

/// A stereo slot's content in one certificate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Setting {
    /// 0: none or unknown; 1: not stereogenic; 2: unspecified but possible.
    State(u8),
    Tetra {
        ligands: [Ligand; 4],
        chirality: Chirality,
    },
    Double {
        begin_ref: Ligand,
        end_ref: Ligand,
        begin_ligands: [Option<Ligand>; 2],
        end_ligands: [Option<Ligand>; 2],
        config: DoubleBondConfig,
    },
}

pub(crate) const NOT_STEREOGENIC: u8 = 1;
pub(crate) const POSSIBLE: u8 = 2;

/// Per-vertex tetrahedral slots and per-bond double-bond slots.
#[derive(Clone, Debug)]
pub(crate) struct Settings {
    pub(crate) tetra: Vec<Setting>,
    pub(crate) double: Vec<Setting>,
}

impl Settings {
    pub(crate) fn empty(n: usize, m: usize) -> Self {
        Self {
            tetra: vec![Setting::State(0); n],
            double: vec![Setting::State(0); m],
        }
    }
}

pub(crate) struct Canonical {
    pub(crate) certificate: Vec<u8>,
    /// The leaf order that gives `certificate` (position -> vertex).
    pub(crate) lab: Vec<u32>,
}

#[derive(Clone)]
struct Partition {
    lab: Vec<u32>,
    pos: Vec<u32>,
    cell_of: Vec<u32>,
    cell_len: Vec<u32>,
    cells: usize,
}

struct Refiner {
    key: Vec<u128>,
    touched: Vec<u32>,
    affected: Vec<u32>,
    in_queue: Vec<bool>,
    queue: VecDeque<u32>,
}

impl Refiner {
    fn new(n: usize) -> Self {
        Self {
            key: vec![0; n],
            touched: Vec::new(),
            affected: Vec::new(),
            in_queue: vec![false; n],
            queue: VecDeque::new(),
        }
    }

    fn push(&mut self, start: u32) {
        if !self.in_queue[start as usize] {
            self.in_queue[start as usize] = true;
            self.queue.push_back(start);
        }
    }

    /// The equitable partition of the initial colouring, every cell a splitter.
    fn initial(&mut self, g: &ColoredGraph) -> Partition {
        let n = g.n;
        let mut lab: Vec<u32> = (0..n as u32).collect();
        lab.sort_by_key(|&v| g.class[v as usize]);
        let mut p = Partition {
            pos: vec![0; n],
            cell_of: vec![0; n],
            cell_len: vec![0; n],
            cells: 0,
            lab,
        };
        let mut start = 0usize;
        for i in 1..=n {
            if i == n || g.class[p.lab[i] as usize] != g.class[p.lab[i - 1] as usize] {
                p.cell_len[start] = (i - start) as u32;
                for j in start..i {
                    p.cell_of[p.lab[j] as usize] = start as u32;
                    p.pos[p.lab[j] as usize] = j as u32;
                }
                p.cells += 1;
                self.push(start as u32);
                start = i;
            }
        }
        self.refine(&mut p, g);
        p
    }

    fn refine(&mut self, p: &mut Partition, g: &ColoredGraph) {
        while let Some(w) = self.queue.pop_front() {
            self.in_queue[w as usize] = false;
            if p.cells == g.n {
                continue;
            }
            let w = w as usize;
            let len = p.cell_len[w] as usize;
            for &u in &p.lab[w..w + len] {
                for &(v, code) in &g.adj[u as usize] {
                    let v = v as usize;
                    if self.key[v] == 0 {
                        self.touched.push(v as u32);
                    }
                    self.key[v] += WEIGHT[code as usize];
                }
            }
            self.affected.clear();
            for &v in &self.touched {
                self.affected.push(p.cell_of[v as usize]);
            }
            self.affected.sort_unstable();
            self.affected.dedup();
            let affected = std::mem::take(&mut self.affected);
            for &c in &affected {
                self.split(p, c as usize);
            }
            self.affected = affected;
            for &v in &self.touched {
                self.key[v as usize] = 0;
            }
            self.touched.clear();
        }
    }

    fn split(&mut self, p: &mut Partition, c: usize) {
        let len = p.cell_len[c] as usize;
        if len <= 1 {
            return;
        }
        let key = &self.key;
        let first = key[p.lab[c] as usize];
        if p.lab[c..c + len].iter().all(|v| key[*v as usize] == first) {
            return;
        }
        p.lab[c..c + len].sort_unstable_by_key(|v| key[*v as usize]);
        for i in c..c + len {
            p.pos[p.lab[i] as usize] = i as u32;
        }
        let mut start = c;
        for i in c + 1..=c + len {
            if i == c + len || self.key[p.lab[i] as usize] != self.key[p.lab[i - 1] as usize] {
                p.cell_len[start] = (i - start) as u32;
                for j in start..i {
                    p.cell_of[p.lab[j] as usize] = start as u32;
                }
                if start != c {
                    p.cells += 1;
                }
                self.push(start as u32);
                start = i;
            }
        }
    }

    fn individualize(&mut self, p: &mut Partition, v: u32) {
        let c = p.cell_of[v as usize] as usize;
        let len = p.cell_len[c] as usize;
        let at = p.pos[v as usize] as usize;
        p.lab.swap(c, at);
        p.pos[p.lab[c] as usize] = c as u32;
        p.pos[p.lab[at] as usize] = at as u32;
        p.cell_len[c] = 1;
        p.cell_len[c + 1] = (len - 1) as u32;
        for j in c + 1..c + len {
            p.cell_of[p.lab[j] as usize] = (c + 1) as u32;
        }
        p.cells += 1;
        self.push(c as u32);
    }
}

/// Cell id per vertex of the equitable refinement of the stereo-free colouring.
pub(crate) fn equitable_cells(g: &ColoredGraph) -> Vec<u32> {
    let mut refiner = Refiner::new(g.n);
    refiner.initial(g).cell_of
}

struct Leaf {
    lab: Vec<u32>,
    certificate: Vec<u8>,
    path: Vec<u32>,
}

struct Search<'a> {
    g: &'a ColoredGraph,
    settings: &'a Settings,
    refiner: Refiner,
    first: Option<Leaf>,
    best: Option<Leaf>,
    automorphisms: Vec<Vec<u32>>,
    #[cfg(test)]
    stats: SearchStats,
}

/// Test instrumentation: leaves visited, and those whose certificate differs from the
/// first leaf's (a leaf not automorphic to it).
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default)]
struct SearchStats {
    leaves: usize,
    unlike_first: usize,
}

/// Canonicalize; the result is independent of input vertex order.
pub(crate) fn canonicalize(g: &ColoredGraph, settings: &Settings) -> Canonical {
    ENTRIES.with(|count| count.set(count.get() + 1));
    match run(g, settings).best {
        Some(best) => Canonical {
            certificate: best.certificate,
            lab: best.lab,
        },
        None => Canonical {
            certificate: certificate(g, settings, &[], &[]),
            lab: Vec::new(),
        },
    }
}

/// The whole search; `best` holds the canonical leaf.
fn run<'a>(g: &'a ColoredGraph, settings: &'a Settings) -> Search<'a> {
    let mut search = Search {
        g,
        settings,
        refiner: Refiner::new(g.n),
        first: None,
        best: None,
        automorphisms: Vec::new(),
        #[cfg(test)]
        stats: SearchStats::default(),
    };
    let root = search.refiner.initial(g);
    let mut prefix = Vec::new();
    search.explore(root, &mut prefix);
    search
}

fn common_prefix(a: &[u32], b: &[u32]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}

impl Search<'_> {
    /// Explore the subtree under `p`. `Some(level)` asks the caller chain to resume at the
    /// node of that depth: the rest of this subtree is the image of an explored one under a
    /// just-found automorphism.
    fn explore(&mut self, p: Partition, prefix: &mut Vec<u32>) -> Option<usize> {
        if p.cells == self.g.n {
            return self.leaf(&p, prefix);
        }
        let mut target = 0usize;
        while p.cell_len[target] == 1 {
            target += 1;
        }
        let len = p.cell_len[target] as usize;
        let members: Vec<u32> = p.lab[target..target + len].to_vec();
        let mut explored: Vec<u32> = Vec::new();
        for &v in &members {
            if !explored.is_empty() && self.pruned(v, &explored, prefix) {
                continue;
            }
            let mut child = p.clone();
            self.refiner.individualize(&mut child, v);
            self.refiner.refine(&mut child, self.g);
            prefix.push(v);
            let jump = self.explore(child, prefix);
            prefix.pop();
            explored.push(v);
            if let Some(level) = jump
                && level < prefix.len()
            {
                return Some(level);
            }
        }
        None
    }

    fn pruned(&self, v: u32, explored: &[u32], prefix: &[u32]) -> bool {
        let generators: Vec<&Vec<u32>> = self
            .automorphisms
            .iter()
            .filter(|gamma| prefix.iter().all(|&x| gamma[x as usize] == x))
            .collect();
        if generators.is_empty() {
            return false;
        }
        let mut parent: Vec<u32> = (0..self.g.n as u32).collect();
        fn find(parent: &mut [u32], mut x: u32) -> u32 {
            while parent[x as usize] != x {
                let next = parent[parent[x as usize] as usize];
                parent[x as usize] = next;
                x = next;
            }
            x
        }
        for gamma in generators {
            for (x, &y) in gamma.iter().enumerate() {
                let (a, b) = (find(&mut parent, x as u32), find(&mut parent, y));
                if a != b {
                    parent[a.max(b) as usize] = a.min(b);
                }
            }
        }
        let root = find(&mut parent, v);
        explored.iter().any(|&u| find(&mut parent, u) == root)
    }

    fn record_automorphism(&mut self, from: &[u32], to: &[u32]) {
        if self.automorphisms.len() < MAX_STORED_AUTOMORPHISMS {
            let mut gamma = vec![0u32; self.g.n];
            for (i, &x) in from.iter().enumerate() {
                gamma[x as usize] = to[i];
            }
            self.automorphisms.push(gamma);
        }
    }

    fn leaf(&mut self, p: &Partition, prefix: &[u32]) -> Option<usize> {
        let cert = certificate(self.g, self.settings, &p.lab, &p.pos);
        #[cfg(test)]
        {
            self.stats.leaves += 1;
            if self.first.as_ref().is_some_and(|f| f.certificate != cert) {
                self.stats.unlike_first += 1;
            }
        }
        let Some(first) = &self.first else {
            let leaf = Leaf {
                lab: p.lab.clone(),
                certificate: cert.clone(),
                path: prefix.to_vec(),
            };
            self.first = Some(leaf);
            self.best = Some(Leaf {
                lab: p.lab.clone(),
                certificate: cert,
                path: prefix.to_vec(),
            });
            return None;
        };
        if cert == first.certificate {
            let (from, level) = (first.lab.clone(), common_prefix(prefix, &first.path));
            self.record_automorphism(&from, &p.lab);
            return Some(level);
        }
        let best = self.best.as_ref().expect("best is set with first");
        if cert == best.certificate {
            let (from, level) = (best.lab.clone(), common_prefix(prefix, &best.path));
            self.record_automorphism(&from, &p.lab);
            return Some(level);
        }
        if cert < best.certificate {
            self.best = Some(Leaf {
                lab: p.lab.clone(),
                certificate: cert,
                path: prefix.to_vec(),
            });
        }
        None
    }
}

fn ligand_rank(ligand: Ligand, pos: &[u32]) -> u64 {
    match ligand {
        Ligand::ImplicitHydrogen => 0,
        Ligand::Vertex(v) => u64::from(pos[v]) + 1,
    }
}

fn setting_byte(setting: &Setting, pos: &[u32]) -> u8 {
    match *setting {
        Setting::State(state) => state,
        Setting::Tetra { ligands, chirality } => {
            let mut ranks = ligands.map(|l| ligand_rank(l, pos));
            let odd = sort_parity_is_odd(&mut ranks);
            match chirality.flipped_if(odd) {
                Chirality::Anticlockwise => 3,
                Chirality::Clockwise => 4,
            }
        }
        Setting::Double {
            begin_ref,
            end_ref,
            begin_ligands,
            end_ligands,
            config,
        } => {
            let least = |ligands: [Option<Ligand>; 2]| {
                ligands
                    .iter()
                    .flatten()
                    .map(|l| ligand_rank(*l, pos))
                    .min()
                    .unwrap_or(0)
            };
            let mut config = config;
            if ligand_rank(begin_ref, pos) != least(begin_ligands) {
                config = config.flipped();
            }
            if ligand_rank(end_ref, pos) != least(end_ligands) {
                config = config.flipped();
            }
            match config {
                DoubleBondConfig::Cis => 3,
                DoubleBondConfig::Trans => 4,
            }
        }
    }
}

/// The graph relabelled by `lab` (position -> vertex), with stereo relative to that order.
pub(crate) fn certificate(
    g: &ColoredGraph,
    settings: &Settings,
    lab: &[u32],
    pos: &[u32],
) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + g.n * 7 + g.bonds.len() * 10);
    out.extend_from_slice(&(g.n as u32).to_le_bytes());
    for &v in lab {
        out.extend_from_slice(&g.attrs[v as usize]);
        out.push(setting_byte(&settings.tetra[v as usize], pos));
    }
    let mut edges: Vec<(u32, u32, u8, u8)> = g
        .bonds
        .iter()
        .enumerate()
        .map(|(i, &(a, b, code))| {
            let (pa, pb) = (pos[a as usize], pos[b as usize]);
            (
                pa.min(pb),
                pa.max(pb),
                code,
                setting_byte(&settings.double[i], pos),
            )
        })
        .collect();
    edges.sort_unstable();
    out.extend_from_slice(&(edges.len() as u32).to_le_bytes());
    for (a, b, code, state) in edges {
        out.extend_from_slice(&a.to_le_bytes());
        out.extend_from_slice(&b.to_le_bytes());
        out.push(code);
        out.push(state);
    }
    out
}

#[cfg(test)]
mod tests {
    //! The search on k three-membered and k six-membered rings in separate components, whose
    //! vertices colour refinement alone cannot tell apart. Green proves that with the
    //! distance-profile classes every cell there is an orbit (no leaf differs from the first)
    //! and the search stays small, and that with colour refinement only (the planted arm)
    //! each interleaving of the two ring kinds is its own leaf class. It does not bound the
    //! search on graphs whose ties the profile also misses (strongly regular graphs, for
    //! example); those stay correct but may be slow.
    use super::*;
    use crate::graph::BondOrder;

    fn rings(k: usize, profile: bool) -> ColoredGraph {
        let single = BondOrder::Single.code();
        let mut adj: Vec<Vec<(u32, u8)>> = Vec::new();
        let mut bonds = Vec::new();
        for copy in 0..2 * k {
            // Alternate the two kinds, so input order does not group them.
            let size = if copy % 2 == 0 { 3 } else { 6 };
            let base = adj.len();
            adj.extend((0..size).map(|_| Vec::new()));
            for i in 0..size {
                let (a, b) = (base + i, base + (i + 1) % size);
                adj[a].push((b as u32, single));
                adj[b].push((a as u32, single));
                bonds.push((a as u32, b as u32, single));
            }
        }
        // Every vertex a CH2 carbon.
        let attrs = vec![[0, 6, 0, 0, 0, 2]; adj.len()];
        let class = initial_classes(&attrs, &adj, profile);
        ColoredGraph {
            n: attrs.len(),
            attrs,
            adj,
            bonds,
            class,
        }
    }

    fn stats(g: &ColoredGraph) -> SearchStats {
        run(g, &Settings::empty(g.n, g.bonds.len())).stats
    }

    #[test]
    fn distance_profiles_keep_wl_tied_ring_components_to_one_leaf_class() {
        for k in [4, 8] {
            let g = rings(k, true);
            let s = stats(&g);
            assert_eq!(s.unlike_first, 0, "k {k}: {s:?}");
            assert!(s.leaves <= 4 * g.n, "k {k}, n {}: {s:?}", g.n);
        }
    }

    #[test]
    fn planted_colour_refinement_only_mixes_the_ring_kinds() {
        // Vertex 0 is in the first three-membered ring, vertex 3 in the first six-membered.
        for k in [2, 4, 8] {
            let tied = equitable_cells(&rings(k, false));
            let apart = equitable_cells(&rings(k, true));
            assert_eq!(tied[0], tied[3], "k {k}: colour refinement separated them");
            assert_ne!(
                apart[0], apart[3],
                "k {k}: the profile did not separate them"
            );
        }
        // Two of each kind: C(4, 2) = 6 orders of the ring kinds along a leaf, no two
        // automorphic, so at least five leaves differ from the first. (Not four of each: a
        // class whose first leaf is neither the first nor the best finds no automorphism and
        // is searched exhaustively, up to 8! * 6^4 * 12^4, about 1.1e12 leaves.)
        let s = stats(&rings(2, false));
        assert!(s.unlike_first >= 5, "{s:?}");
    }
}
